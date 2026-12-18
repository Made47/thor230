//! Tryb `map`: zapala po jednym indeksie matrycy i czeka na naciśnięcie klawisza (evdev, bez zależności).

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Read;
use std::os::unix::io::AsRawFd;
use std::time::{Duration, Instant};

use thor_core::{apply_perkey, frame, put_key, Device, Error, CMD_WRITE_PERKEY, PERKEY_LEN, PERKEY_SLOTS};

const EV_KEY: u16 = 1;
const KEY_A: usize = 30;

const fn ioc_read(nr: u64, len: usize) -> u64 {
    (2 << 30) | ((len as u64) << 16) | ((b'E' as u64) << 8) | nr
}

/// Kody klawiszy Linuksa -> nazwy (jak w evdev, bez KEY_).
fn key_name(code: u16) -> String {
    const NAMES: &[(u16, &str)] = &[
        (1, "ESC"), (2, "1"), (3, "2"), (4, "3"), (5, "4"), (6, "5"), (7, "6"), (8, "7"), (9, "8"), (10, "9"),
        (11, "0"), (12, "MINUS"), (13, "EQUAL"), (14, "BACKSPACE"), (15, "TAB"), (16, "Q"), (17, "W"), (18, "E"),
        (19, "R"), (20, "T"), (21, "Y"), (22, "U"), (23, "I"), (24, "O"), (25, "P"), (26, "LEFTBRACE"),
        (27, "RIGHTBRACE"), (28, "ENTER"), (29, "LEFTCTRL"), (30, "A"), (31, "S"), (32, "D"), (33, "F"), (34, "G"),
        (35, "H"), (36, "J"), (37, "K"), (38, "L"), (39, "SEMICOLON"), (40, "APOSTROPHE"), (41, "GRAVE"),
        (42, "LEFTSHIFT"), (43, "BACKSLASH"), (44, "Z"), (45, "X"), (46, "C"), (47, "V"), (48, "B"), (49, "N"),
        (50, "M"), (51, "COMMA"), (52, "DOT"), (53, "SLASH"), (54, "RIGHTSHIFT"), (56, "LEFTALT"), (57, "SPACE"),
        (58, "CAPSLOCK"), (59, "F1"), (60, "F2"), (61, "F3"), (62, "F4"), (63, "F5"), (64, "F6"), (65, "F7"),
        (66, "F8"), (67, "F9"), (68, "F10"), (70, "SCROLLLOCK"), (87, "F11"), (88, "F12"), (97, "RIGHTCTRL"),
        (99, "SYSRQ"), (100, "RIGHTALT"), (102, "HOME"), (103, "UP"), (104, "PAGEUP"), (105, "LEFT"), (106, "RIGHT"),
        (107, "END"), (108, "DOWN"), (109, "PAGEDOWN"), (110, "INSERT"), (111, "DELETE"), (119, "PAUSE"),
        (125, "LEFTMETA"), (126, "RIGHTMETA"), (127, "COMPOSE"),
    ];
    NAMES.iter().find(|(c, _)| *c == code).map(|(_, n)| n.to_string()).unwrap_or_else(|| format!("KOD_{code}"))
}

struct Kbd {
    file: File,
    name: String,
    path: String,
}

fn keyboards() -> Vec<Kbd> {
    let mut paths: Vec<_> = fs::read_dir("/dev/input")
        .map(|r| r.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    paths.retain(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("event")));
    paths.sort();
    let mut out = vec![];
    for p in paths {
        let Ok(file) = fs::OpenOptions::new().read(true).custom_flags_nonblock().open(&p) else { continue };
        let fd = file.as_raw_fd();
        let mut bits = [0u8; 96];
        let r = unsafe { libc::ioctl(fd, ioc_read(0x20 + EV_KEY as u64, bits.len()) as _, bits.as_mut_ptr()) };
        if r < 0 || bits[KEY_A / 8] & (1 << (KEY_A % 8)) == 0 {
            continue;
        }
        let mut name = [0u8; 256];
        unsafe { libc::ioctl(fd, ioc_read(0x06, name.len()) as _, name.as_mut_ptr()) };
        let end = name.iter().position(|&b| b == 0).unwrap_or(0);
        out.push(Kbd { file, name: String::from_utf8_lossy(&name[..end]).into(), path: p.display().to_string() });
    }
    out
}

trait NonBlock {
    fn custom_flags_nonblock(&mut self) -> &mut Self;
}
impl NonBlock for fs::OpenOptions {
    fn custom_flags_nonblock(&mut self) -> &mut Self {
        use std::os::unix::fs::OpenOptionsExt;
        self.custom_flags(libc::O_NONBLOCK)
    }
}

const EVENT_SIZE: usize = std::mem::size_of::<libc::input_event>();

fn drain(kbds: &mut [Kbd]) {
    let mut buf = [0u8; EVENT_SIZE * 64];
    for k in kbds.iter_mut() {
        while matches!(k.file.read(&mut buf), Ok(n) if n > 0) {}
    }
}

fn wait_key(kbds: &mut [Kbd], timeout: Duration) -> Option<String> {
    let end = Instant::now() + timeout;
    let mut buf = [0u8; EVENT_SIZE * 64];
    loop {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return None;
        }
        let mut fds: Vec<libc::pollfd> =
            kbds.iter().map(|k| libc::pollfd { fd: k.file.as_raw_fd(), events: libc::POLLIN, revents: 0 }).collect();
        let r = unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as _, left.as_millis() as i32) };
        if r <= 0 {
            continue;
        }
        for (i, pfd) in fds.iter().enumerate() {
            if pfd.revents & libc::POLLIN == 0 {
                continue;
            }
            while let Ok(n) = kbds[i].file.read(&mut buf) {
                if n == 0 {
                    break;
                }
                for ev in buf[..n].chunks_exact(EVENT_SIZE) {
                    let e: libc::input_event = unsafe { std::ptr::read_unaligned(ev.as_ptr() as *const _) };
                    if e.type_ == EV_KEY && e.value == 1 {
                        return Some(key_name(e.code));
                    }
                }
            }
        }
    }
}

pub fn run(dev: &Device, from: u8, timeout_s: f32) -> Result<(), Error> {
    let mut kbds = keyboards();
    if kbds.is_empty() {
        return Err(Error::Invalid(
            "Nie znaleziono żadnej klawiatury w /dev/input (uruchom przez sudo albo dodaj się do grupy input).".into(),
        ));
    }
    for k in &kbds {
        println!("Nasłuch: {} ({})", k.path, k.name);
    }
    println!("\nDla każdego indeksu zaświeci się JEDEN klawisz na biało. Naciśnij go.");
    println!("Jeśli nic się nie świeci - odczekaj {timeout_s} s (pominięcie). Ctrl+C przerywa.\n");

    let original = dev.read_cfg()?;
    let out = std::path::PathBuf::from("thor_keymap.json");
    let mut mapping: BTreeMap<u8, Option<String>> = BTreeMap::new();
    let timeout = Duration::from_secs_f32(timeout_s.max(0.5));

    for idx in from..PERKEY_SLOTS as u8 {
        if idx == from {
            apply_perkey(dev, &[(idx, [0xFF; 3])])?;
        } else {
            let mut table = [0u8; PERKEY_LEN];
            put_key(&mut table, idx, [0xFF; 3]);
            dev.set_feature(&frame(CMD_WRITE_PERKEY, PERKEY_LEN, &table))?;
        }
        drain(&mut kbds);
        let got = wait_key(&mut kbds, timeout);
        println!("  indeks {idx:3}: {}", got.as_deref().unwrap_or("-"));
        mapping.insert(idx, got.map(|g| format!("KEY_{g}")));
        // zapis po każdym kroku - Ctrl+C nie gubi wyników
        let json: Vec<String> = mapping
            .iter()
            .map(|(k, v)| format!(" \"{k}\": {}", v.as_ref().map(|s| format!("\"{s}\"")).unwrap_or("null".into())))
            .collect();
        fs::write(&out, format!("{{\n{}\n}}\n", json.join(",\n")))?;
        std::thread::sleep(Duration::from_millis(300));
    }
    println!("Mapa zapisana: {}", fs::canonicalize(&out).unwrap_or(out).display());
    let cur = dev.read_cfg()?;
    println!("Przywracam poprzedni efekt.");
    dev.write_cfg(&cur, &original, &[9, 10])?;
    Ok(())
}
