//! Register map and value codecs for the `VT_nrf54L` mouse family.
//!
//! Addresses are derived from the vendor bundle's `l1` table:
//! profile bases `0x600 + 0x400 * profile`, with per-profile offsets such as
//! report rate (`640`), DPI X/Y lists (`648`/`712`), active stage (`664`),
//! debounce (`704`), sleep (`706`) and correction flags (`707`).

use crate::error::{Error, Result};

/// First profile base address.
pub const PROFILE_BASE: u32 = 0x0600;
/// Distance between profile register blocks.
pub const PROFILE_STRIDE: u32 = 0x0400;
/// Number of onboard profile slots in the vendor map.
pub const PROFILE_COUNT: usize = 8;

/// Current profile index register (direct address `0x010c`).
pub const REG_CONFIG_CURRENT: u32 = 0x010c;

/// Per-profile register offsets.
pub const OFFSET_REPORT_RATE: u32 = 640;
/// Key scan rate.
pub const OFFSET_SCAN_RATE: u32 = 641;
/// Motion sync switch.
pub const OFFSET_MOTION: u32 = 645;
/// DPI X stages (7 × little-endian u16).
pub const OFFSET_DPI_X: u32 = 648;
/// Highest enabled DPI stage index (`count - 1`).
pub const OFFSET_DPI_ENABLE_GEAR: u32 = 662;
/// Active DPI stage index.
pub const OFFSET_DPI_CUR: u32 = 664;
/// Press debounce.
pub const OFFSET_DOWNDELAY: u32 = 704;
/// Release debounce.
pub const OFFSET_LIFTDELAY: u32 = 705;
/// Sleep timeout in minutes.
pub const OFFSET_SLEEPTIME: u32 = 706;
/// Bit 0: linear correction (angle snapping); bit 1: ripple control.
pub const OFFSET_LINEAR_RIPPLE: u32 = 707;
/// Sensor angle offset.
pub const OFFSET_SENSORANGLE: u32 = 708;
/// Glass surface tracking.
pub const OFFSET_GLASS: u32 = 709;
/// DPI Y stages (7 × little-endian u16).
pub const OFFSET_DPI_Y: u32 = 712;

/// Number of DPI stages in the vendor register block.
pub const DPI_STAGE_COUNT: usize = 7;

/// Raw report-rate codes in slot order (125 Hz … 8000 Hz).
pub const POLLING_CODES: [u8; 7] = [8, 4, 2, 1, 132, 130, 129];
/// Report-rate frequencies corresponding to [`POLLING_CODES`].
pub const POLLING_HZ: [u32; 7] = [125, 250, 500, 1000, 2000, 4000, 8000];

/// Address of a per-profile register.
pub fn profile_addr(profile: u8, offset: u32) -> u32 {
    PROFILE_BASE + (u32::from(profile) % PROFILE_COUNT as u32) * PROFILE_STRIDE + offset
}

/// Decode a raw report-rate code to Hz.
pub fn polling_hz_from_code(code: u8) -> Option<u32> {
    POLLING_CODES
        .iter()
        .position(|&candidate| candidate == code)
        .map(|index| POLLING_HZ[index])
}

/// Encode Hz to a raw report-rate code.
pub fn polling_code_from_hz(hz: u32) -> Option<u8> {
    POLLING_HZ
        .iter()
        .position(|&candidate| candidate == hz)
        .map(|index| POLLING_CODES[index])
}

/// Decode 7 little-endian u16 stages from a 14-byte block.
pub fn decode_stage_list(block: &[u8]) -> Vec<u16> {
    let mut stages = Vec::with_capacity(DPI_STAGE_COUNT);
    for index in 0..DPI_STAGE_COUNT {
        let offset = index * 2;
        let value = match (block.get(offset), block.get(offset + 1)) {
            (Some(low), Some(high)) => u16::from_le_bytes([*low, *high]),
            _ => 0,
        };
        stages.push(value);
    }
    stages
}

/// Encode up to 7 stages into a 14-byte little-endian block (zero padded).
pub fn encode_stage_list(stages: &[u16]) -> [u8; DPI_STAGE_COUNT * 2] {
    let mut out = [0u8; DPI_STAGE_COUNT * 2];
    for (index, value) in stages.iter().take(DPI_STAGE_COUNT).enumerate() {
        let bytes = value.to_le_bytes();
        out[index * 2] = bytes[0];
        out[index * 2 + 1] = bytes[1];
    }
    out
}

/// Decode the linear-correction/ripple flags byte.
pub fn decode_correction_flags(byte: u8) -> (bool, bool) {
    (byte & 1 != 0, byte & 2 != 0)
}

/// Encode the linear-correction/ripple flags byte.
pub fn encode_correction_flags(angle_snap: bool, ripple_control: bool) -> u8 {
    u8::from(angle_snap) | (u8::from(ripple_control) << 1)
}

/// Validate a profile index.
pub fn validate_profile(index: u8) -> Result<()> {
    if usize::from(index) >= PROFILE_COUNT {
        return Err(Error::InvalidInput(format!(
            "profile index {index} outside 0..={}",
            PROFILE_COUNT - 1
        )));
    }
    Ok(())
}

/// Validate a DPI value accepted by the UI (100–26000 CPI).
pub fn validate_dpi(value: u16) -> Result<()> {
    if !(100..=26000).contains(&value) {
        return Err(Error::InvalidInput(format!(
            "DPI {value} outside 100..=26000"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_addresses_match_vendor_offsets() {
        assert_eq!(profile_addr(0, OFFSET_REPORT_RATE), 0x0880);
        assert_eq!(profile_addr(0, OFFSET_DPI_X), 0x0888);
        assert_eq!(profile_addr(0, OFFSET_DPI_CUR), 0x0898);
        assert_eq!(profile_addr(0, OFFSET_DPI_Y), 0x08c8);
        assert_eq!(profile_addr(1, OFFSET_REPORT_RATE), 0x0c80);
    }

    #[test]
    fn polling_codes_round_trip() {
        for (code, hz) in POLLING_CODES.iter().zip(POLLING_HZ) {
            assert_eq!(polling_hz_from_code(*code), Some(hz));
            assert_eq!(polling_code_from_hz(hz), Some(*code));
        }
        assert_eq!(polling_hz_from_code(0x82), Some(4000));
        assert_eq!(polling_hz_from_code(0), None);
        assert_eq!(polling_code_from_hz(1234), None);
    }

    #[test]
    fn stage_lists_round_trip() {
        let stages = [400_u16, 800, 1200, 1600, 3200, 6400, 26000];
        let block = encode_stage_list(&stages);
        assert_eq!(block.len(), 14);
        assert_eq!(decode_stage_list(&block), stages.to_vec());
        assert_eq!(
            decode_stage_list(&[0x90, 0x01]),
            vec![400, 0, 0, 0, 0, 0, 0]
        );
    }

    #[test]
    fn correction_flags_round_trip() {
        assert_eq!(decode_correction_flags(0b11), (true, true));
        assert_eq!(decode_correction_flags(0b10), (false, true));
        assert_eq!(encode_correction_flags(true, false), 1);
        assert_eq!(encode_correction_flags(false, true), 2);
    }
}
