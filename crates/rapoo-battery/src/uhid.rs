//! Virtual HID battery device via `/dev/uhid` (safe byte-buffer encoding).
//!
//! The virtual device exposes a standard HID Battery Strength and Charging
//! usage. The kernel's `hid-input` turns it into a `power_supply` device, which
//! UPower picks up like a Bluetooth mouse battery.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

const UHID_GET_REPORT: u32 = 9;
const UHID_GET_REPORT_REPLY: u32 = 10;
const UHID_CREATE2: u32 = 11;
const UHID_INPUT2: u32 = 12;
const UHID_SET_REPORT: u32 = 13;
const UHID_SET_REPORT_REPLY: u32 = 14;
const EVENT_SIZE: usize = 4 + 128 + 64 + 64 + 2 + 2 + 4 * 4 + 4096;
const BUS_VIRTUAL: u16 = 0x06;
const REPORT_ID: u8 = 0x01;
const EIO: u16 = 5;

/// Report descriptor: Battery Strength (Generic Device Controls 0x06:0x20),
/// Battery System Charging (0x85:0x44) plus a harmless, never-pressed Mute key
/// so `hid-input` creates an input node.
#[rustfmt::skip]
pub const DESCRIPTOR: &[u8] = &[
    0x05, 0x0c,       // Usage Page (Consumer)
    0x09, 0x01,       // Usage (Consumer Control)
    0xa1, 0x01,       // Collection (Application)
    0x85, REPORT_ID,  //   Report ID
    0x05, 0x06,       //   Usage Page (Generic Device Controls)
    0x09, 0x20,       //   Usage (Battery Strength)
    0x15, 0x00,       //   Logical Minimum (0)
    0x25, 0x64,       //   Logical Maximum (100)
    0x75, 0x08,       //   Report Size (8)
    0x95, 0x01,       //   Report Count (1)
    0x81, 0x02,       //   Input (Data,Var,Abs)
    0x05, 0x85,       //   Usage Page (Battery System)
    0x09, 0x44,       //   Usage (Charging)
    0x15, 0x00,       //   Logical Minimum (0)
    0x25, 0x01,       //   Logical Maximum (1)
    0x75, 0x01,       //   Report Size (1)
    0x95, 0x01,       //   Report Count (1)
    0x81, 0x02,       //   Input (Data,Var,Abs)
    0x05, 0x0c,       //   Usage Page (Consumer)
    0x09, 0xe2,       //   Usage (Mute)
    0x25, 0x01,       //   Logical Maximum (1)
    0x75, 0x01,       //   Report Size (1)
    0x81, 0x02,       //   Input (Data,Var,Abs)
    0x75, 0x06,       //   Report Size (6)
    0x81, 0x03,       //   Input (Const) padding
    0xc0,             // End Collection
];

fn put_u16(dst: &mut [u8], value: u16) {
    dst[..2].copy_from_slice(&value.to_ne_bytes());
}

fn put_u32(dst: &mut [u8], value: u32) {
    dst[..4].copy_from_slice(&value.to_ne_bytes());
}

fn put_str(dst: &mut [u8], value: &str) {
    let len = value.len().min(dst.len().saturating_sub(1));
    dst[..len].copy_from_slice(&value.as_bytes()[..len]);
}

/// Build a `UHID_CREATE2` event.
pub fn create_event(name: &str, uniq: &str, vendor: u32, product: u32) -> Vec<u8> {
    let mut event = vec![0u8; EVENT_SIZE];
    put_u32(&mut event[0..4], UHID_CREATE2);
    put_str(&mut event[4..132], name);
    put_str(&mut event[132..196], "rapoo-battery");
    put_str(&mut event[196..260], uniq);
    put_u16(&mut event[260..262], DESCRIPTOR.len() as u16);
    put_u16(&mut event[262..264], BUS_VIRTUAL);
    put_u32(&mut event[264..268], vendor);
    put_u32(&mut event[268..272], product);
    put_u32(&mut event[272..276], 1);
    event[280..280 + DESCRIPTOR.len()].copy_from_slice(DESCRIPTOR);
    event
}

/// Build a `UHID_INPUT2` event with `[report_id, percent, flags]`.
/// `flags` bit 0 is Charging, bit 1 is the never-pressed Mute key.
pub fn input_event(percent: u8, charging: bool) -> Vec<u8> {
    let percent = percent.min(100);
    let mut event = vec![0u8; 4 + 2 + 3];
    put_u32(&mut event[0..4], UHID_INPUT2);
    put_u16(&mut event[4..6], 3);
    event[6] = REPORT_ID;
    event[7] = percent;
    event[8] = u8::from(charging);
    event
}

fn get_report_reply(request_id: [u8; 4], report_number: u8, report: [u8; 3]) -> Vec<u8> {
    let mut reply = vec![0u8; 12 + 3];
    put_u32(&mut reply[0..4], UHID_GET_REPORT_REPLY);
    reply[4..8].copy_from_slice(&request_id);
    if report_number == REPORT_ID {
        put_u16(&mut reply[8..10], 0);
        put_u16(&mut reply[10..12], 3);
        reply[12..15].copy_from_slice(&report);
    } else {
        put_u16(&mut reply[8..10], EIO);
        put_u16(&mut reply[10..12], 0);
        reply.truncate(12);
    }
    reply
}

fn set_report_reply(request_id: [u8; 4]) -> Vec<u8> {
    let mut reply = vec![0u8; 10];
    put_u32(&mut reply[0..4], UHID_SET_REPORT_REPLY);
    reply[4..8].copy_from_slice(&request_id);
    put_u16(&mut reply[8..10], EIO);
    reply
}

/// Virtual battery device handle.
pub struct VirtualBattery {
    writer: Arc<Mutex<File>>,
    report: Arc<Mutex<[u8; 3]>>,
    events: Option<JoinHandle<()>>,
}

impl VirtualBattery {
    /// Create the virtual HID device (requires write access to `/dev/uhid`).
    pub fn create(name: &str, uniq: &str, vendor: u32, product: u32) -> io::Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/uhid")?;
        let reader = file.try_clone()?;
        let writer = Arc::new(Mutex::new(file));
        {
            let mut guard = writer.lock().unwrap_or_else(|poison| poison.into_inner());
            guard.write_all(&create_event(name, uniq, vendor, product))?;
        }
        let report = Arc::new(Mutex::new([REPORT_ID, 0, 0]));
        let thread_writer = Arc::clone(&writer);
        let thread_report = Arc::clone(&report);
        let events = std::thread::spawn(move || event_loop(reader, thread_writer, thread_report));
        Ok(Self {
            writer,
            report,
            events: Some(events),
        })
    }

    /// Publish a new battery percentage and charging state.
    pub fn update(&self, percent: u8, charging: bool) -> io::Result<()> {
        let percent = percent.min(100);
        {
            let mut guard = self
                .report
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            *guard = [REPORT_ID, percent, u8::from(charging)];
        }
        let event = input_event(percent, charging);
        let mut guard = self
            .writer
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        guard.write_all(&event)
    }
}

impl Drop for VirtualBattery {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.writer.lock() {
            let _ = guard.write_all(&1u32.to_ne_bytes());
        }
        if let Some(events) = self.events.take() {
            let _ = events.join();
        }
    }
}

fn event_loop(mut reader: File, writer: Arc<Mutex<File>>, report: Arc<Mutex<[u8; 3]>>) {
    let mut buffer = vec![0u8; EVENT_SIZE];
    loop {
        let read = match reader.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(read) => read,
        };
        if read < 4 {
            continue;
        }
        let event_type = u32::from_ne_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]);
        let reply = match event_type {
            UHID_GET_REPORT if read >= 10 => {
                let request_id = [buffer[4], buffer[5], buffer[6], buffer[7]];
                let report_number = buffer[8];
                let current = *report.lock().unwrap_or_else(|poison| poison.into_inner());
                get_report_reply(request_id, report_number, current)
            }
            UHID_SET_REPORT if read >= 8 => {
                let request_id = [buffer[4], buffer[5], buffer[6], buffer[7]];
                set_report_reply(request_id)
            }
            _ => continue,
        };
        let mut guard = writer.lock().unwrap_or_else(|poison| poison.into_inner());
        if guard.write_all(&reply).is_err() {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptor_has_battery_strength() {
        assert!(DESCRIPTOR.windows(2).any(|pair| pair == [0x05, 0x06]));
        assert!(DESCRIPTOR.windows(2).any(|pair| pair == [0x09, 0x20]));
        assert!(DESCRIPTOR.windows(2).any(|pair| pair == [0x05, 0x85]));
        assert!(DESCRIPTOR.windows(2).any(|pair| pair == [0x09, 0x44]));
        assert!(DESCRIPTOR.windows(2).any(|pair| pair == [0x85, REPORT_ID]));
    }

    #[test]
    fn create_and_input_events_have_expected_layout() {
        let event = create_event("Rapoo VT2", "rapoo-linux-battery", 0x24ae, 0x1422);
        assert_eq!(event.len(), EVENT_SIZE);
        assert_eq!(&event[0..4], &UHID_CREATE2.to_ne_bytes());
        assert_eq!(&event[4..13], b"Rapoo VT2");
        assert_eq!(&event[196..215], b"rapoo-linux-battery");
        assert_eq!(
            u16::from_ne_bytes([event[260], event[261]]),
            DESCRIPTOR.len() as u16
        );
        assert_eq!(u16::from_ne_bytes([event[262], event[263]]), BUS_VIRTUAL);
        assert_eq!(&event[280..280 + DESCRIPTOR.len()], DESCRIPTOR);

        let input = input_event(87, false);
        assert_eq!(&input[0..4], &UHID_INPUT2.to_ne_bytes());
        assert_eq!(u16::from_ne_bytes([input[4], input[5]]), 3);
        assert_eq!(&input[6..9], &[REPORT_ID, 87, 0]);

        let charging = input_event(87, true);
        assert_eq!(&charging[6..9], &[REPORT_ID, 87, 1]);
    }

    #[test]
    fn get_report_reply_carries_current_percent() {
        let reply = get_report_reply([1, 2, 3, 4], REPORT_ID, [REPORT_ID, 64, 1]);
        assert_eq!(&reply[0..4], &UHID_GET_REPORT_REPLY.to_ne_bytes());
        assert_eq!(&reply[4..8], &[1, 2, 3, 4]);
        assert_eq!(u16::from_ne_bytes([reply[10], reply[11]]), 3);
        assert_eq!(&reply[12..15], &[REPORT_ID, 64, 1]);
        let error = get_report_reply([1, 2, 3, 4], 2, [REPORT_ID, 64, 1]);
        assert_eq!(error.len(), 12);
        assert_eq!(u16::from_ne_bytes([error[8], error[9]]), EIO);
    }
}
