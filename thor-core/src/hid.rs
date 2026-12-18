//! Dostęp do klawiatury.
//!
//! Kabel USB (331a:5023): raporty Feature 0x06 (520 bajtów) interfejsu 1.
//! Odbiornik 2.4 GHz (3554:fa09): raporty Output/Input 0x13 (20 bajtów) interfejsu 1 - te same
//! polecenia co na kablu (inne numery), dane cięte na kawałki po 14 bajtów, każdy potwierdzany
//! echem przez klawiaturę - patrz [`rf`].
//!
//! - Linux: hidraw (ioctl / read / write, bez dodatkowych bibliotek).
//! - Windows / macOS: hidapi. Na Windows każda kolekcja HID jest osobnym urządzeniem,
//!   więc próbujemy kolejnych kandydatów, aż któryś odpowie.

use std::collections::VecDeque;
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
    /// odbiornik 2.4 GHz
    #[cfg(target_os = "linux")]
    RfHidraw(Mutex<std::fs::File>),
    #[cfg(not(target_os = "linux"))]
    RfHid(Mutex<hidapi::HidDevice>),
    RfMock(Mutex<RfMock>),
}

/// Sposób połączenia z klawiaturą.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    Cable,
    Receiver,
}

/// Klawiatura (interfejs konfiguracyjny).
pub struct Device {
    /// Ścieżka urządzenia (do wyświetlania; na Linuksie /dev/hidrawN).
    pub path: PathBuf,
    /// Pokaż ramki zamiast wysyłać.
    pub dry_run: bool,
    pub link: Link,
    backend: Backend,
}

#[doc(hidden)]
#[derive(Default)]
pub struct Mock {
    pub sent: Vec<Vec<u8>>,
    pub get_response: Vec<u8>,
}

/// Atrapa odbiornika: każdy zapisany raport wraca jako echo, odczyt konfiguracji zwraca podane kawałki.
#[doc(hidden)]
#[derive(Default)]
pub struct RfMock {
    pub sent: Vec<Vec<u8>>,
    pub cfg_reply: Vec<[u8; rf::REPORT_LEN]>,
    pub queue: VecDeque<[u8; rf::REPORT_LEN]>,
}

// ---------------------------------------------------------------- odbiornik 2.4 GHz

pub mod rf {
    //! Protokół odbiornika 2.4 GHz (z nagrań programu Genesis):
    //!
    //! raport 20 bajtów: `13 POLECENIE LICZBA_CZĘŚCI NR_CZĘŚCI DŁUGOŚĆ dane[14] SUMA`,
    //! gdzie SUMA = suma bajtów 0-18 (mod 256). Klawiatura odsyła każdą część jako echo
    //! (raport wejściowy 0x13); odczyt konfiguracji `44` zwraca blok w 10 częściach.
    //!
    //! | kabel (Feature 0x06) | odbiornik |
    //! |---|---|
    //! | 0x84 odczyt konfiguracji | 0x44 |
    //! | 0x04 zapis konfiguracji | 0x04 |
    //! | 0x0A kolory efektów | 0x09 |
    //! | 0x06 kolory klawiszy | 0x02 |

    pub const REPORT_ID: u8 = 0x13;
    pub const REPORT_LEN: usize = 20;
    pub const CHUNK: usize = 14;
    pub const CMD_READ_CFG: u8 = 0x44;

    /// Polecenie kabla -> polecenie odbiornika (None = nieobsługiwane przez odbiornik).
    pub fn command_for(cable_cmd: u8) -> Option<u8> {
        match cable_cmd {
            crate::CMD_WRITE_CFG => Some(0x04),
            crate::CMD_WRITE_COLORS => Some(0x09),
            crate::CMD_WRITE_PERKEY => Some(0x02),
            _ => None,
        }
    }

    pub fn checksum(r: &[u8]) -> u8 {
        r[..REPORT_LEN - 1].iter().fold(0u8, |a, &b| a.wrapping_add(b))
    }

    /// Dzieli dane na raporty (pusta tablica = jedno puste zapytanie, np. odczyt).
    pub fn reports(cmd: u8, data: &[u8]) -> Vec<[u8; REPORT_LEN]> {
        let parts: Vec<&[u8]> = if data.is_empty() { vec![&[]] } else { data.chunks(CHUNK).collect() };
        let total = parts.len() as u8;
        parts
            .iter()
            .enumerate()
            .map(|(i, part)| {
                let mut r = [0u8; REPORT_LEN];
                r[0] = REPORT_ID;
                r[1] = cmd;
                r[2] = total;
                r[3] = i as u8;
                r[4] = part.len() as u8;
                r[5..5 + part.len()].copy_from_slice(part);
                r[REPORT_LEN - 1] = checksum(&r);
                r
            })
            .collect()
    }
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
        find_path_for(VID, PID)
    }

    /// Szuka /dev/hidrawN z interfejsem 1 urządzenia vid:pid.
    pub fn find_path_for(vid: u16, pid: u16) -> Option<PathBuf> {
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
            if id == Some((vid as u32, pid as u32)) && phys.ends_with("input1") {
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

    /// Czeka na raport wejściowy (ms); None = brak w tym czasie.
    pub fn read_timeout(f: &std::fs::File, buf: &mut [u8], ms: i32) -> Result<Option<usize>> {
        use std::io::Read;
        let mut pfd = libc::pollfd { fd: f.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        let r = unsafe { libc::poll(&mut pfd, 1, ms) };
        if r < 0 {
            return Err(Error::Io(io::Error::last_os_error()));
        }
        if r == 0 {
            return Ok(None);
        }
        let mut f = f;
        Ok(Some(f.read(buf)?))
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

    /// Kolekcje odbiornika 2.4 GHz (interfejs 1 najpierw).
    pub fn receiver_candidates(api: &HidApi) -> Vec<DeviceInfo> {
        let mut c: Vec<DeviceInfo> = api
            .device_list()
            .filter(|d| d.vendor_id() == crate::RECEIVER_VID && d.product_id() == crate::RECEIVER_PID)
            .cloned()
            .collect();
        c.sort_by_key(|d| (if d.interface_number() == 1 { 0 } else { 1 }, if d.usage_page() >= 0xFF00 { 0 } else { 1 }));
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
    /// Wyszukuje i otwiera klawiaturę: najpierw kabel USB (331a:5023), potem odbiornik 2.4 GHz (3554:fa09).
    pub fn open(dry_run: bool) -> Result<Device> {
        match Self::open_cable(dry_run) {
            Err(Error::NotFound) => Self::open_receiver(dry_run),
            r => r,
        }
    }

    /// Tylko odbiornik 2.4 GHz.
    pub fn open_receiver(dry_run: bool) -> Result<Device> {
        #[cfg(target_os = "linux")]
        {
            let path = linux::find_path_for(crate::RECEIVER_VID, crate::RECEIVER_PID).ok_or(Error::NotFound)?;
            if !linux::accessible(&path) {
                return Err(Error::NoAccess(path));
            }
            let f = std::fs::OpenOptions::new().read(true).write(true).open(&path)?;
            Ok(Device { path, dry_run, link: Link::Receiver, backend: Backend::RfHidraw(Mutex::new(f)) })
        }
        #[cfg(not(target_os = "linux"))]
        {
            let api = native::api()?;
            let cands = native::receiver_candidates(&api);
            for info in &cands {
                let Ok(dev) = api.open_path(info.path()) else { continue };
                let d = Device {
                    path: PathBuf::from(info.path().to_string_lossy().into_owned()),
                    dry_run,
                    link: Link::Receiver,
                    backend: Backend::RfHid(Mutex::new(dev)),
                };
                // zapytanie 0x07 (program Genesis wysyła je przy starcie) - odpowiada tylko właściwa kolekcja
                if d.rf_exchange(&rf::reports(0x07, &[])[0], 0x07, 1).is_ok() {
                    return Ok(d);
                }
            }
            Err(Error::NotFound)
        }
    }

    fn open_cable(dry_run: bool) -> Result<Device> {
        #[cfg(target_os = "linux")]
        {
            let path = linux::find_path().ok_or(Error::NotFound)?;
            if !dry_run && !linux::accessible(&path) {
                return Err(Error::NoAccess(path));
            }
            Ok(Device { path, dry_run, link: Link::Cable, backend: Backend::Hidraw })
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
                                link: Link::Cable,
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
            link: Link::Cable,
            backend: Backend::Mock(Mutex::new(Mock { sent: vec![], get_response })),
        }
    }

    /// Atrapa odbiornika; `cfg_reply` - kawałki odpowiedzi na odczyt konfiguracji.
    #[doc(hidden)]
    pub fn mocked_rf(cfg_reply: Vec<[u8; rf::REPORT_LEN]>) -> Device {
        Device {
            path: PathBuf::from("mock-rf"),
            dry_run: false,
            link: Link::Receiver,
            backend: Backend::RfMock(Mutex::new(RfMock { cfg_reply, ..Default::default() })),
        }
    }

    #[doc(hidden)]
    pub fn sent(&self) -> Vec<Vec<u8>> {
        match &self.backend {
            Backend::Mock(m) => m.lock().unwrap().sent.clone(),
            Backend::RfMock(m) => m.lock().unwrap().sent.clone(),
            #[allow(unreachable_patterns)]
            _ => vec![],
        }
    }

    fn is_mock(&self) -> bool {
        matches!(self.backend, Backend::Mock(_) | Backend::RfMock(_))
    }

    fn is_rf(&self) -> bool {
        self.link == Link::Receiver
    }

    // ---- odbiornik: zapis raportu i odczyt raportów 0x13

    fn rf_write(&self, r: &[u8; rf::REPORT_LEN]) -> Result<()> {
        match &self.backend {
            Backend::RfMock(m) => {
                let mut m = m.lock().unwrap();
                m.sent.push(r.to_vec());
                if r[1] == rf::CMD_READ_CFG {
                    let reply = m.cfg_reply.clone();
                    m.queue.extend(reply);
                } else {
                    m.queue.push_back(*r);
                }
                Ok(())
            }
            #[cfg(target_os = "linux")]
            Backend::RfHidraw(f) => {
                use std::io::Write;
                let mut f = f.lock().unwrap();
                f.write_all(r)?;
                Ok(())
            }
            #[cfg(not(target_os = "linux"))]
            Backend::RfHid(d) => {
                d.lock().unwrap().write(r).map_err(|e| Error::Io(std::io::Error::other(e.to_string())))?;
                Ok(())
            }
            _ => Err(Error::Invalid("to nie jest odbiornik".into())),
        }
    }

    /// Następny raport 0x13 (inne raporty interfejsu - mysz, multimedia - są pomijane).
    fn rf_read(&self, timeout_ms: u64) -> Result<Option<[u8; rf::REPORT_LEN]>> {
        let deadline = std::time::Instant::now() + Duration::from_millis(timeout_ms);
        loop {
            let left = deadline.saturating_duration_since(std::time::Instant::now()).as_millis() as i32;
            let mut buf = [0u8; 64];
            let n = match &self.backend {
                Backend::RfMock(m) => match m.lock().unwrap().queue.pop_front() {
                    Some(r) => {
                        buf[..rf::REPORT_LEN].copy_from_slice(&r);
                        rf::REPORT_LEN
                    }
                    None => return Ok(None),
                },
                #[cfg(target_os = "linux")]
                Backend::RfHidraw(f) => match linux::read_timeout(&f.lock().unwrap(), &mut buf, left.max(0))? {
                    Some(n) => n,
                    None => return Ok(None),
                },
                #[cfg(not(target_os = "linux"))]
                Backend::RfHid(d) => {
                    let n = d
                        .lock()
                        .unwrap()
                        .read_timeout(&mut buf, left.max(0))
                        .map_err(|e| Error::Io(std::io::Error::other(e.to_string())))?;
                    if n == 0 {
                        return Ok(None);
                    }
                    n
                }
                _ => return Ok(None),
            };
            if n >= rf::REPORT_LEN && buf[0] == rf::REPORT_ID {
                let mut r = [0u8; rf::REPORT_LEN];
                r.copy_from_slice(&buf[..rf::REPORT_LEN]);
                return Ok(Some(r));
            }
            if left <= 0 {
                return Ok(None);
            }
        }
    }

    /// Wysyła raport i czeka na odpowiedź z tym samym poleceniem; `want` - ile raportów odebrać.
    /// Bez odpowiedzi ponawia (program Genesis też czasem wysyła część drugi raz).
    fn rf_exchange(&self, r: &[u8; rf::REPORT_LEN], cmd: u8, want: usize) -> Result<Vec<[u8; rf::REPORT_LEN]>> {
        for _attempt in 0..3 {
            self.rf_write(r)?;
            let mut got = vec![];
            while got.len() < want {
                match self.rf_read(if got.is_empty() { 300 } else { 150 })? {
                    Some(resp) if resp[1] == cmd => got.push(resp),
                    Some(_) => {}
                    None => break,
                }
            }
            if got.len() == want {
                return Ok(got);
            }
        }
        Err(Error::BadResponse("Klawiatura nie odpowiada przez odbiornik (włącz ją albo naciśnij klawisz, żeby ją obudzić)".into()))
    }

    /// Wysyła dane przez odbiornik: każda część musi wrócić jako echo.
    fn rf_send(&self, cmd: u8, data: &[u8]) -> Result<()> {
        for r in rf::reports(cmd, data) {
            if self.dry_run {
                println!("[dry-run] OUT 0x13: {}", hex(&r));
                continue;
            }
            let echo = self.rf_exchange(&r, cmd, 1)?;
            if echo[0] != r {
                return Err(Error::BadResponse(format!("Odbiornik potwierdził inną część: {}", hex(&echo[0]))));
            }
        }
        Ok(())
    }

    pub fn set_feature(&self, f: &[u8; FRAME_LEN]) -> Result<()> {
        assert_eq!(f[0], 0x06);
        if self.is_rf() {
            if f[1] == CMD_READ_CFG {
                return Ok(()); // odczyt robi read_cfg
            }
            let cmd = rf::command_for(f[1]).ok_or_else(|| {
                Error::Invalid(
                    "Przez odbiornik 2.4 GHz nie działa jeszcze przemapowanie klawiszy, makra ani przywracanie \
                     ustawień fabrycznych - do tego podłącz klawiaturę kablem."
                        .into(),
                )
            })?;
            let len = (usize::from(f[6]) | usize::from(f[7]) << 8).min(FRAME_LEN - 8);
            return self.rf_send(cmd, &f[8..8 + len]);
        }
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
            _ => unreachable!(),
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
            _ => return Err(Error::Invalid("odbiornik nie używa raportów Feature".into())),
        };
        Ok(buf[..n.min(FRAME_LEN)].to_vec())
    }

    /// Odczyt konfiguracji przez odbiornik: zapytanie 0x44, odpowiedź w 10 częściach.
    fn rf_read_cfg(&self) -> Result<Config> {
        let req = rf::reports(rf::CMD_READ_CFG, &[])[0];
        if self.dry_run && !self.is_mock() {
            println!("[dry-run] OUT 0x13: {}", hex(&req));
            let mut c = [0u8; CFG_LEN];
            c[CFG_LEN - 2..].copy_from_slice(&TRAILER);
            return Ok(c);
        }
        let total = CFG_LEN.div_ceil(rf::CHUNK);
        let parts = self.rf_exchange(&req, rf::CMD_READ_CFG, total)?;
        let mut block = [0u8; CFG_LEN];
        for p in &parts {
            if rf::checksum(p) != p[rf::REPORT_LEN - 1] {
                return Err(Error::BadResponse(format!("Zła suma kontrolna: {}", hex(p))));
            }
            let (idx, n) = (usize::from(p[3]), usize::from(p[4]).min(rf::CHUNK));
            let at = idx * rf::CHUNK;
            if at + n > CFG_LEN {
                return Err(Error::BadResponse(format!("Nieoczekiwana część: {}", hex(p))));
            }
            block[at..at + n].copy_from_slice(&p[5..5 + n]);
        }
        if block[CFG_LEN - 2..] != TRAILER {
            return Err(Error::BadResponse(format!("Blok bez znacznika 5a a5 ({})", hex(&block[CFG_LEN - 4..]))));
        }
        Ok(block)
    }

    /// Odczyt 128-bajtowego bloku konfiguracji (komenda 0x84 + GET_REPORT).
    pub fn read_cfg(&self) -> Result<Config> {
        if self.is_rf() {
            return self.rf_read_cfg();
        }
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
