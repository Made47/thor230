//! Informacje o podłączonych urządzeniach Thor 230 (z sysfs, bez komunikacji z klawiaturą).

use std::fs;
use std::path::{Path, PathBuf};

use crate::{PID, RECEIVER_PID, RECEIVER_VID, VID};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceInfo {
    /// true = klawiatura na kablu USB, false = odbiornik 2.4 GHz (działa podświetlenie i ustawienia z bloku konfiguracji).
    pub is_cable: bool,
    pub model: String,
    pub vendor: String,
    pub vid: u16,
    pub pid: u16,
    pub bcd: String,
    pub firmware: String,
    pub speed_mbps: String,
    pub bus: String,
    pub devnum: String,
}

impl DeviceInfo {
    pub fn connection_pl(&self) -> &'static str {
        if self.is_cable { "kabel USB" } else { "odbiornik 2.4 GHz" }
    }
    pub fn connection_en(&self) -> &'static str {
        if self.is_cable { "USB cable" } else { "2.4 GHz receiver" }
    }
}

/// bcdDevice w BCD: '0800' -> V8.0.0, '2008' -> V20.0.8 (tak jak w programie Genesis).
pub fn fw_version(bcd: &str) -> String {
    let b: Vec<char> = bcd.chars().collect();
    if b.len() != 4 {
        return if bcd.is_empty() { "?".into() } else { bcd.into() };
    }
    let major: String = b[..2].iter().collect();
    match (major.parse::<u32>(), b[2].to_digit(16), b[3].to_digit(16)) {
        (Ok(m), Some(n), Some(p)) => format!("V{m}.{n}.{p}"),
        _ => bcd.into(),
    }
}

fn read(d: &Path, name: &str) -> String {
    fs::read_to_string(d.join(name)).map(|s| s.trim().to_string()).unwrap_or_default()
}

fn usb_dev_dir(hidraw: &Path) -> Option<PathBuf> {
    let mut d = fs::canonicalize(hidraw.join("device")).ok()?;
    loop {
        if d.join("bcdDevice").exists() {
            return Some(d);
        }
        if !d.pop() {
            return None;
        }
    }
}

/// Linux: z sysfs (bez otwierania urządzenia).
#[cfg(target_os = "linux")]
pub fn device_info() -> Vec<DeviceInfo> {
    device_info_in(Path::new("/sys/class/hidraw"))
}

/// Windows / macOS: z hidapi (nazwa, producent i bcdDevice z deskryptora USB).
#[cfg(not(target_os = "linux"))]
pub fn device_info() -> Vec<DeviceInfo> {
    let Ok(api) = hidapi::HidApi::new() else { return vec![] };
    let mut out: Vec<DeviceInfo> = vec![];
    for d in api.device_list() {
        let (vid, pid) = (d.vendor_id(), d.product_id());
        let is_cable = (vid, pid) == (VID, PID);
        if !is_cable && (vid, pid) != (RECEIVER_VID, RECEIVER_PID) {
            continue;
        }
        if out.iter().any(|o| o.vid == vid && o.pid == pid) {
            continue;
        }
        let bcd = format!("{:04x}", d.release_number());
        out.push(DeviceInfo {
            is_cable,
            model: d.product_string().unwrap_or_default().to_string(),
            vendor: d.manufacturer_string().unwrap_or_default().to_string(),
            vid,
            pid,
            firmware: fw_version(&bcd),
            bcd,
            speed_mbps: String::new(),
            bus: String::new(),
            devnum: String::new(),
        });
    }
    out.sort_by_key(|d| !d.is_cable);
    out
}

#[doc(hidden)]
pub fn device_info_in(root: &Path) -> Vec<DeviceInfo> {
    let mut entries: Vec<PathBuf> = match fs::read_dir(root) {
        Ok(r) => r.flatten().map(|e| e.path()).collect(),
        Err(_) => return vec![],
    };
    entries.sort();
    let mut seen: Vec<PathBuf> = vec![];
    let mut out = vec![];
    for h in entries {
        let Some(d) = usb_dev_dir(&h) else { continue };
        if seen.contains(&d) {
            continue;
        }
        let (Ok(vid), Ok(pid)) = (u16::from_str_radix(&read(&d, "idVendor"), 16), u16::from_str_radix(&read(&d, "idProduct"), 16))
        else {
            continue;
        };
        let is_cable = (vid, pid) == (VID, PID);
        if !is_cable && (vid, pid) != (RECEIVER_VID, RECEIVER_PID) {
            continue;
        }
        seen.push(d.clone());
        let bcd = read(&d, "bcdDevice");
        out.push(DeviceInfo {
            is_cable,
            model: read(&d, "product"),
            vendor: read(&d, "manufacturer"),
            vid,
            pid,
            firmware: fw_version(&bcd),
            bcd,
            speed_mbps: read(&d, "speed"),
            bus: read(&d, "busnum"),
            devnum: read(&d, "devnum"),
        });
    }
    out
}
