//! Dostęp do klawiatury: raporty Feature 0x06 interfejsu konfiguracyjnego.
//!
//! - Linux: hidraw + ioctl (bez dodatkowych bibliotek).
//! - Windows / macOS: hidapi. Na Windows każda kolekcja HID jest osobnym urządzeniem,
//!   więc próbujemy kolejnych kandydatów, aż któryś odpowie na odczyt konfiguracji.

use std::path::PathBuf;
use std::sync::Mutex;
use std::thread::sleep;
use std::time::Duration;

use crate::{backup, frame, Config, Error, Result, CFG_LEN, CMD_READ_CFG, CMD_WRITE_CFG, FRAME_LEN, TRAILER};

enum Backend {
    #[cfg(target_os = "linux")]
    Hidraw,
    #[cfg(not(target_os = "linux"))]
    Hid(Mutex<hidapi::HidDevice>),
    Mock(Mutex<Mock>),
}

/// Klawiatura (interfejs konfiguracyjny).
pub struct Device {
    /// Ścieżka urządzenia (do wyświetlania; na Linuksie /dev/hidrawN).
    pub path: PathBuf,
    /// Pokaż ramki zamiast wysyłać.
    pub dry_run: bool,
    backend: Backend,
}

#[doc(hidden)]
#[derive(Default)]
pub struct Mock {
    pub sent: Vec<Vec<u8>>,
    pub get_response: Vec<u8>,
}

// ---------------------------------------------------------------- Linux: hidraw

#[cfg(target_os = "linux")]
mod linux {
    use std::fs::{self, OpenOptions};
    use std::io;
    use std::os::unix::io::AsRawFd;
    use std::path::{Path, PathBuf};

    use crate::{Error, Result, FRAME_LEN, PID, VID};

    const fn ioc(nr: u64, len: usize) -> u64 {
        // _IOC(_IOC_READ|_IOC_WRITE, 'H', nr, len)
        (3 << 30) | ((len as u64) << 16) | ((b'H' as u64) << 8) | nr
    }
    pub const HIDIOCSFEATURE: u64 = ioc(0x06, FRAME_LEN);
    pub const HIDIOCGFEATURE: u64 = ioc(0x07, FRAME_LEN);

    /// Szuka /dev/hidrawN z interfejsem 1 klawiatury 331a:5023.
    pub fn find_path() -> Option<PathBuf> {
        let mut entries: Vec<_> = fs::read_dir("/sys/class/hidraw").ok()?.flatten().map(|e| e.path()).collect();
        entries.sort();
        for d in entries {
            let Ok(uevent) = fs::read_to_string(d.join("device/uevent")) else { continue };
            let mut id = None;
            let mut phys = String::new();
            for line in uevent.lines() {
                if let Some(v) = line.strip_prefix("HID_ID=") {
                    let p: Vec<_> = v.split(':').collect();
                    if p.len() == 3 {
                        if let (Ok(vid), Ok(pid)) = (u32::from_str_radix(p[1], 16), u32::from_str_radix(p[2], 16)) {
                            id = Some((vid, pid));
                        }
                    }
                } else if let Some(v) = line.strip_prefix("HID_PHYS=") {
                    phys = v.to_string();
                }
            }
            if id == Some((VID as u32, PID as u32)) && phys.ends_with("input1") {
                return Some(Path::new("/dev").join(d.file_name()?));
            }
        }
        None
    }

    pub fn accessible(path: &Path) -> bool {
        use std::os::unix::ffi::OsStrExt;
        let c = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap_or_default();
        unsafe { libc::access(c.as_ptr(), libc::R_OK | libc::W_OK) == 0 }
    }

    pub fn ioctl(path: &Path, req: u64, buf: &mut [u8; FRAME_LEN]) -> Result<usize> {
        let f = OpenOptions::new().read(true).write(true).open(path)?;
        let r = unsafe { libc::ioctl(f.as_raw_fd(), req as _, buf.as_mut_ptr()) };
        if r < 0 {
            return Err(Error::Io(io::Error::last_os_error()));
        }
        Ok(r as usize)
    }
}

// ---------------------------------------------------------------- Windows / macOS: hidapi

#[cfg(not(target_os = "linux"))]
mod native {
    use hidapi::{DeviceInfo, HidApi};

    use crate::{frame, Error, Result, CFG_LEN, CMD_READ_CFG, FRAME_LEN, PID, VID};

    pub fn api() -> Result<HidApi> {
        HidApi::new().map_err(|e| Error::Io(std::io::Error::other(e.to_string())))
    }

    /// Kandydaci w kolejności: kolekcje vendor (0xFF00) interfejsu 1, potem reszta interfejsu 1, potem pozostałe.
    pub fn candidates(api: &HidApi) -> Vec<DeviceInfo> {
        let mut c: Vec<DeviceInfo> =
            api.device_list().filter(|d| d.vendor_id() == VID && d.product_id() == PID).cloned().collect();
        c.sort_by_key(|d| {
            let iface = if d.interface_number() == 1 { 0 } else { 1 };
            let vendor = if d.usage_page() >= 0xFF00 { 0 } else { 1 };
            (iface, vendor)
        });
        c
    }

    /// Sprawdza, czy urządzenie odpowiada na odczyt konfiguracji (ta sama komenda co program Genesis przy starcie).
    pub fn probe(dev: &hidapi::HidDevice) -> bool {
        let cmd = frame(CMD_READ_CFG, CFG_LEN, &[]);
        if dev.send_feature_report(&cmd).is_err() {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
        let mut buf = [0u8; FRAME_LEN];
        buf[0] = 0x06;
        matches!(dev.get_feature_report(&mut buf), Ok(n) if n >= 8 && buf[..8] == cmd[..8])
    }
}

impl Device {
    /// Wyszukuje i otwiera klawiaturę (kabel USB, 331a:5023).
    pub fn open(dry_run: bool) -> Result<Device> {
        #[cfg(target_os = "linux")]
        {
            let path = linux::find_path().ok_or(Error::NotFound)?;
            if !dry_run && !linux::accessible(&path) {
                return Err(Error::NoAccess(path));
            }
            Ok(Device { path, dry_run, backend: Backend::Hidraw })
        }
        #[cfg(not(target_os = "linux"))]
        {
            let api = native::api()?;
            let cands = native::candidates(&api);
            if cands.is_empty() {
                return Err(Error::NotFound);
            }
            let mut last_err = None;
            for info in &cands {
                match api.open_path(info.path()) {
                    Ok(dev) => {
                        if dry_run || native::probe(&dev) {
                            return Ok(Device {
                                path: PathBuf::from(info.path().to_string_lossy().into_owned()),
                                dry_run,
                                backend: Backend::Hid(Mutex::new(dev)),
                            });
                        }
                    }
                    Err(e) => last_err = Some(e.to_string()),
                }
            }
            Err(match last_err {
                Some(e) => Error::Io(std::io::Error::other(e)),
                None => Error::NotFound,
            })
        }
    }

    #[doc(hidden)]
    pub fn mocked(get_response: Vec<u8>) -> Device {
        Device {
            path: PathBuf::from("mock"),
            dry_run: false,
            backend: Backend::Mock(Mutex::new(Mock { sent: vec![], get_response })),
        }
    }

    #[doc(hidden)]
    pub fn sent(&self) -> Vec<Vec<u8>> {
        match &self.backend {
            Backend::Mock(m) => m.lock().unwrap().sent.clone(),
            #[allow(unreachable_patterns)]
            _ => vec![],
        }
    }

    fn is_mock(&self) -> bool {
        matches!(self.backend, Backend::Mock(_))
    }

    pub fn set_feature(&self, f: &[u8; FRAME_LEN]) -> Result<()> {
        assert_eq!(f[0], 0x06);
        if let Backend::Mock(m) = &self.backend {
            m.lock().unwrap().sent.push(f.to_vec());
            return Ok(());
        }
        if self.dry_run {
            println!("[dry-run] SET 0x06: {} | {} …", hex(&f[..8]), hex(&f[8..40]));
            return Ok(());
        }
        match &self.backend {
            #[cfg(target_os = "linux")]
            Backend::Hidraw => {
                let mut buf = *f;
                linux::ioctl(&self.path, linux::HIDIOCSFEATURE, &mut buf)?;
            }
            #[cfg(not(target_os = "linux"))]
            Backend::Hid(d) => {
                d.lock()
                    .unwrap()
                    .send_feature_report(f)
                    .map_err(|e| Error::Io(std::io::Error::other(e.to_string())))?;
            }
            Backend::Mock(_) => unreachable!(),
        }
        sleep(Duration::from_millis(100)); // program Genesis robi ~60–120 ms przerwy między ramkami
        Ok(())
    }

    pub fn get_feature(&self) -> Result<Vec<u8>> {
        let mut buf = [0u8; FRAME_LEN];
        buf[0] = 0x06;
        let n = match &self.backend {
            Backend::Mock(m) => return Ok(m.lock().unwrap().get_response.clone()),
            #[cfg(target_os = "linux")]
            Backend::Hidraw => linux::ioctl(&self.path, linux::HIDIOCGFEATURE, &mut buf)?,
            #[cfg(not(target_os = "linux"))]
            Backend::Hid(d) => d
                .lock()
                .unwrap()
                .get_feature_report(&mut buf)
                .map_err(|e| Error::Io(std::io::Error::other(e.to_string())))?,
        };
        Ok(buf[..n.min(FRAME_LEN)].to_vec())
    }

    /// Odczyt 128-bajtowego bloku konfiguracji (komenda 0x84 + GET_REPORT).
    pub fn read_cfg(&self) -> Result<Config> {
        let cmd = frame(CMD_READ_CFG, CFG_LEN, &[]);
        self.set_feature(&cmd)?;
        if self.dry_run && !self.is_mock() {
            let mut c = [0u8; CFG_LEN];
            c[CFG_LEN - 2..].copy_from_slice(&TRAILER);
            return Ok(c);
        }
        sleep(Duration::from_millis(50));
        let resp = self.get_feature()?;
        if resp.len() < 8 + CFG_LEN || resp[..8] != cmd[..8] {
            return Err(Error::BadResponse(format!(
                "Nieoczekiwana odpowiedź klawiatury: {}",
                hex(&resp[..resp.len().min(8)])
            )));
        }
        let mut block = [0u8; CFG_LEN];
        block.copy_from_slice(&resp[8..8 + CFG_LEN]);
        if block[CFG_LEN - 2..] != TRAILER {
            return Err(Error::BadResponse(format!(
                "Blok bez znacznika 5a a5 ({})",
                hex(&block[CFG_LEN - 4..])
            )));
        }
        Ok(block)
    }

    /// Zapis bloku konfiguracji; zmienione mogą być tylko bajty z `allowed`. Zwraca ścieżkę kopii.
    pub fn write_cfg(&self, old: &Config, new: &Config, allowed: &[usize]) -> Result<Option<PathBuf>> {
        let changed: Vec<usize> = (0..CFG_LEN).filter(|&i| old[i] != new[i]).collect();
        if let Some(bad) = changed.iter().find(|i| !allowed.contains(i)) {
            return Err(Error::Refused(format!("zmiana bajtu {bad} spoza dozwolonych {allowed:?}")));
        }
        self.write_cfg_any(old, new)
    }

    /// Zapis bloku bez ograniczeń (np. przywracanie kopii).
    pub fn write_cfg_any(&self, old: &Config, new: &Config) -> Result<Option<PathBuf>> {
        if new[CFG_LEN - 2..] != TRAILER {
            return Err(Error::Invalid("blok konfiguracji bez znacznika 5a a5 - nic nie zapisano".into()));
        }
        let bk = if self.dry_run || self.is_mock() { None } else { Some(backup(old)?) };
        self.set_feature(&frame(CMD_WRITE_CFG, CFG_LEN, new))?;
        Ok(bk)
    }
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect::<Vec<_>>().join(" ")
}
