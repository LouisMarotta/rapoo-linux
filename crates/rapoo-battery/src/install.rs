//! Installer/uninstaller for the systemd service, udev rule and binary.

use std::fs;
use std::io;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;
use std::process::Command;

const SERVICE_PATH: &str = "/etc/systemd/system/rapoo-battery.service";
const RULE_PATH: &str = "/etc/udev/rules.d/60-rapoo-battery.rules";
const BIN_PATH: &str = "/usr/local/bin/rapoo-battery";
const SERVICE: &str = include_str!("../../../packaging/systemd/rapoo-battery.service");
const RULE: &str = include_str!("../../../packaging/udev/60-rapoo-battery.rules");

fn require_root() -> io::Result<()> {
    let uid = fs::metadata("/proc/self")?.uid();
    if uid != 0 {
        return Err(io::Error::other(
            "this command must be run as root (sudo rapoo-battery install)",
        ));
    }
    Ok(())
}

fn run(command: &str, args: &[&str]) -> io::Result<()> {
    let status = Command::new(command).args(args).status()?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "{command} {} failed with {status}",
            args.join(" ")
        )));
    }
    Ok(())
}

/// Install the binary, service and udev rule, then enable the service.
pub fn install() -> io::Result<()> {
    require_root()?;
    let current = std::env::current_exe()?;
    if current != Path::new(BIN_PATH) {
        if let Some(parent) = Path::new(BIN_PATH).parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(&current, BIN_PATH)?;
        fs::set_permissions(BIN_PATH, fs::Permissions::from_mode(0o755))?;
    }
    fs::write(SERVICE_PATH, SERVICE)?;
    fs::write(RULE_PATH, RULE)?;
    run("systemctl", &["daemon-reload"])?;
    run("udevadm", &["control", "--reload-rules"])?;
    run(
        "udevadm",
        &["trigger", "--subsystem-match=input", "--action=change"],
    )?;
    run("systemctl", &["enable", "--now", "rapoo-battery.service"])?;
    println!("Installed rapoo-battery:");
    println!("  {BIN_PATH}");
    println!("  {SERVICE_PATH}");
    println!("  {RULE_PATH}");
    println!("The mouse battery should appear in UPower within a few seconds.");
    Ok(())
}

/// Stop/disable the service and remove installed files.
pub fn uninstall() -> io::Result<()> {
    require_root()?;
    let _ = run("systemctl", &["disable", "--now", "rapoo-battery.service"]);
    let _ = fs::remove_file(SERVICE_PATH);
    let _ = fs::remove_file(RULE_PATH);
    let _ = fs::remove_file(BIN_PATH);
    let _ = run("systemctl", &["daemon-reload"]);
    let _ = run("udevadm", &["control", "--reload-rules"]);
    let _ = run(
        "udevadm",
        &["trigger", "--subsystem-match=input", "--action=change"],
    );
    println!("Removed rapoo-battery service, udev rule and binary.");
    Ok(())
}
