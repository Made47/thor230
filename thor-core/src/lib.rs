//! thor-core – protokół podświetlenia Genesis Thor 230 TKL Wireless (Linux, hidraw).
//!
//! Komunikacja z KLAWIATURĄ podłączoną kablem USB (331a:5023, „BY Tech Thor 230 Wireless”),
//! interfejs 1, Feature report 0x06, zawsze 520 B:
//!
//! ```text
//! 06 CMD 00 00 01 00 LEN_lo LEN_hi | dane
//! CMD 0x84  odczyt bloku konfiguracji (128 B, kończy się 5a a5) -> potem GET_REPORT 0x06
//! CMD 0x04  zapis bloku konfiguracji (128 B)
//! CMD 0x0a  zapis tabeli kolorów efektów (512 B, 5a a5 na pozycji 506)
//! CMD 0x06  zapis tabeli „Własny” (384 B): R[0..125], G[126..251], B[252..377]
//! ```
//!
//! Blok konfiguracji: `[9]` = 1 dla trybu Własny, `[10]` = numer efektu,
//! `[56+2e]` = natężenie efektu e (0–4), `[57+2e]` = (prędkość << 4) | kolor (0 = jeden kolor, 7 = wielokolorowy).
//! Tabela 0x0a: efekt e ma 7 kolorów RGB od indeksu 7·e (slot 0 = kolor wybrany w programie).
//!
//! Odbiornik 2.4 GHz (3554:fa09, „Compx”) ma inny protokół – przez niego sterowanie nie działa.

pub mod effects;
pub mod hid;
pub mod hw;
pub mod info;
pub mod keymap;
pub mod profiles;
pub mod remap;

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub use effects::{effect, EffectInfo, EFFECTS};
pub use hid::Device;
pub use info::{device_info, fw_version, DeviceInfo};
pub use keymap::{resolve_keys, Key, ALIASES, GROUPS, KEYMAP, LAYOUT};
pub use profiles::Profile;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub const VID: u16 = 0x331A;
pub const PID: u16 = 0x5023;
pub const RECEIVER_VID: u16 = 0x3554;
pub const RECEIVER_PID: u16 = 0xFA09;

pub const FRAME_LEN: usize = 520;
pub const CFG_LEN: usize = 128;
pub const COLORS_LEN: usize = 512;
pub const PERKEY_SLOTS: usize = 126; // matryca 21 kolumn × 6 rzędów: indeks = 6·kolumna + rząd
pub const PERKEY_LEN: usize = 384; // pole długości ramki 0x06 (0x0180)
pub const TRAILER: [u8; 2] = [0x5A, 0xA5];
pub const PAIR_BASE: usize = 56;
pub const MAX_EFFECT: u8 = 34;
pub const CUSTOM_EFFECT: u8 = 0x15;

pub const CMD_READ_CFG: u8 = 0x84;
pub const CMD_WRITE_CFG: u8 = 0x04;
pub const CMD_WRITE_COLORS: u8 = 0x0A;
pub const CMD_WRITE_PERKEY: u8 = 0x06;

pub type Rgb = [u8; 3];
pub type Config = [u8; CFG_LEN];

// ---------------------------------------------------------------- błędy

#[derive(Debug)]
pub enum Error {
    NotFound,
    NoAccess(PathBuf),
    Io(std::io::Error),
    BadResponse(String),
    Refused(String),
    Invalid(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NotFound => write!(
                f,
                "Nie znaleziono klawiatury Thor 230 - ani na kablu USB (331a:5023), ani przez odbiornik 2.4 GHz (3554:fa09).\n\
                 Podłącz kabel albo odbiornik; przy odbiorniku obudź klawiaturę dowolnym klawiszem."
            ),
            Error::NoAccess(p) => {
                if cfg!(target_os = "linux") {
                    write!(f, "Brak dostępu do {}.\n\nDodaj regułę udev (raz):\n{}", p.display(), UDEV_HINT)
                } else {
                    write!(f, "Brak dostępu do {}.", p.display())
                }
            }
            Error::Io(e) => write!(f, "Błąd komunikacji z klawiaturą: {e}"),
            Error::BadResponse(s) => write!(f, "{s} - przerywam, nic nie zapisano."),
            Error::Refused(s) => write!(f, "Odmowa: {s}"),
            Error::Invalid(s) => write!(f, "{s}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

pub const UDEV_RULE: &str = r#"KERNEL=="hidraw*", ATTRS{idVendor}=="331a", ATTRS{idProduct}=="5023", TAG+="uaccess"
KERNEL=="hidraw*", ATTRS{idVendor}=="3554", ATTRS{idProduct}=="fa09", TAG+="uaccess""#;
pub const UDEV_HINT: &str = "printf '%s\\n' 'KERNEL==\"hidraw*\", ATTRS{idVendor}==\"331a\", ATTRS{idProduct}==\"5023\", TAG+=\"uaccess\"' \
'KERNEL==\"hidraw*\", ATTRS{idVendor}==\"3554\", ATTRS{idProduct}==\"fa09\", TAG+=\"uaccess\"' \
| sudo tee /etc/udev/rules.d/70-thor230.rules\n\
sudo udevadm control --reload-rules && sudo udevadm trigger";

// ---------------------------------------------------------------- ramki

/// Ramka Feature 0x06: nagłówek `06 CMD 00 00 01 00 LEN` + dane, dopełniona zerami do 520 B.
pub fn frame(cmd: u8, length: usize, data: &[u8]) -> [u8; FRAME_LEN] {
    assert!(8 + data.len() <= FRAME_LEN, "ramka za długa");
    let mut f = [0u8; FRAME_LEN];
    f[..8].copy_from_slice(&[0x06, cmd, 0x00, 0x00, 0x01, 0x00, (length & 0xFF) as u8, (length >> 8) as u8]);
    f[8..8 + data.len()].copy_from_slice(data);
    f
}

pub fn pair_idx(eff: u8) -> usize {
    PAIR_BASE + 2 * eff as usize
}

/// Czy efekt ma własną parę bajtów (natężenie / prędkość+kolor)?
pub fn has_params(eff: u8) -> bool {
    (1..=MAX_EFFECT).contains(&eff) && effect(eff).is_none_or(|e| e.params)
}

/// Bajty bloku konfiguracji, które wolno zmienić przy zmianie efektu `eff`.
pub fn allowed_bytes(eff: u8) -> Vec<usize> {
    let mut a = vec![9, 10];
    if has_params(eff) {
        a.push(pair_idx(eff));
        a.push(pair_idx(eff) + 1);
    }
    a
}

/// Stan bloku konfiguracji w czytelnej postaci (po polsku).
pub fn describe(block: &Config) -> String {
    let eff = block[10];
    let name = effect(eff).map(|e| e.name_pl).unwrap_or("(nieznany)");
    let mut txt = format!("efekt={eff:#04x} {name}  tryb_własny={}", block[9]);
    if has_params(eff) {
        let (b, sc) = (block[pair_idx(eff)], block[pair_idx(eff) + 1]);
        let col = if sc & 0x0F == 7 { "wielokolorowy".to_string() } else { format!("jeden kolor (slot {})", sc & 0x0F) };
        txt += &format!("  natężenie={b}  prędkość={}  kolor={col}", sc >> 4);
    }
    txt
}

/// Odczytane parametry bieżącego efektu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectState {
    pub effect: u8,
    pub custom: bool,
    pub brightness: u8,
    pub speed: u8,
    pub multicolor: bool,
}

pub fn effect_state(block: &Config) -> EffectState {
    let eff = block[10];
    let (mut brightness, mut speed, mut multicolor) = (4, 4, false);
    if has_params(eff) {
        let (b, sc) = (block[pair_idx(eff)], block[pair_idx(eff) + 1]);
        brightness = b.min(4);
        speed = (sc >> 4).min(4);
        multicolor = sc & 0x0F == 7;
    }
    EffectState { effect: eff, custom: block[9] == 1, brightness, speed, multicolor }
}

// ---------------------------------------------------------------- pliki pomocnicze

/// Katalog ustawień:
/// Linux `~/.config/thorctl` (wspólny z wersją w Pythonie), macOS `~/Library/Application Support/thorctl`,
/// Windows `%APPDATA%\thorctl`. Zmienna THORCTL_CONFIG_DIR nadpisuje wszystko.
pub fn config_dir() -> PathBuf {
    if let Some(x) = std::env::var_os("THORCTL_CONFIG_DIR").filter(|v| !v.is_empty()) {
        return PathBuf::from(x);
    }
    let home = || std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    if cfg!(windows) {
        if let Some(x) = std::env::var_os("APPDATA").filter(|v| !v.is_empty()) {
            return PathBuf::from(x).join("thorctl");
        }
        return std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_else(home).join("thorctl");
    }
    if cfg!(target_os = "macos") {
        return home().join("Library").join("Application Support").join("thorctl");
    }
    if let Some(x) = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(x).join("thorctl");
    }
    home().join(".config").join("thorctl")
}

#[cfg(unix)]
fn timestamp() -> String {
    // czas lokalny
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO).as_secs() as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&secs, &mut tm) };
    format!(
        "{:04}{:02}{:02}-{:02}{:02}{:02}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec
    )
}

#[cfg(not(unix))]
fn timestamp() -> String {
    // UTC (bez dodatkowych zależności); algorytm „civil from days” H. Hinnanta
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO).as_secs() as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}{m:02}{d:02}-{:02}{:02}{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

/// Zapisuje kopię bloku konfiguracji, zwraca ścieżkę.
pub fn backup(block: &Config) -> Result<PathBuf> {
    let dir = config_dir();
    fs::create_dir_all(&dir)?;
    let mut path = dir.join(format!("backup-{}.bin", timestamp()));
    let mut n = 1;
    while path.exists() {
        path = dir.join(format!("backup-{}-{n}.bin", timestamp()));
        n += 1;
    }
    fs::write(&path, block)?;
    prune_backups(&dir, MAX_BACKUPS);
    Ok(path)
}

/// Ile kopii bloku konfiguracji trzymać (najstarsze są usuwane).
pub const MAX_BACKUPS: usize = 50;

fn prune_backups(dir: &Path, keep: usize) {
    let mut files: Vec<(SystemTime, PathBuf)> = fs::read_dir(dir)
        .map(|r| r.flatten().collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.starts_with("backup-") && n.ends_with(".bin")
        })
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    if files.len() <= keep {
        return;
    }
    files.sort();
    for (_, p) in &files[..files.len() - keep] {
        let _ = fs::remove_file(p);
    }
}

/// Czy klawiatura jest podłączona kablem (bez otwierania urządzenia - tanie, do odpytywania co kilka sekund).
pub fn cable_connected() -> bool {
    device_info().iter().any(|d| d.is_cable)
}

pub fn load_backup(path: &Path) -> Result<Config> {
    let data = fs::read(path)?;
    if data.len() != CFG_LEN || data[CFG_LEN - 2..] != TRAILER {
        return Err(Error::Invalid("To nie wygląda na kopię bloku konfiguracji.".into()));
    }
    let mut c = [0u8; CFG_LEN];
    c.copy_from_slice(&data);
    Ok(c)
}

pub const PALETTE: [Rgb; 7] = [
    [0xFF, 0x00, 0x00],
    [0x00, 0xFF, 0x00],
    [0x00, 0x00, 0xFF],
    [0xFF, 0xFF, 0x00],
    [0xFF, 0x00, 0xFF],
    [0x00, 0xFF, 0xFF],
    [0xFF, 0xFF, 0xFF],
];

/// Domyślna tabela 0x0a (taka, jaką wysyła program Genesis): efekty 1–13 mają paletę 7 kolorów.
pub fn default_colors() -> [u8; COLORS_LEN] {
    let mut t = [0u8; COLORS_LEN];
    for e in 1..14 {
        for (s, c) in PALETTE.iter().enumerate() {
            let i = 3 * (7 * e + s);
            t[i..i + 3].copy_from_slice(c);
        }
    }
    t[506..508].copy_from_slice(&TRAILER);
    t
}

fn colors_cache() -> PathBuf {
    config_dir().join("colors_0a.bin")
}

/// Tabeli 0x0a nie da się odczytać z klawiatury - trzymamy jej kopię lokalnie.
pub fn load_colors() -> [u8; COLORS_LEN] {
    if let Ok(d) = fs::read(colors_cache()) {
        if d.len() == COLORS_LEN && d[506..508] == TRAILER {
            let mut t = [0u8; COLORS_LEN];
            t.copy_from_slice(&d);
            return t;
        }
    }
    default_colors()
}

pub fn save_colors(t: &[u8; COLORS_LEN]) -> Result<()> {
    fs::create_dir_all(config_dir())?;
    fs::write(colors_cache(), t)?;
    Ok(())
}

pub fn effect_color(table: &[u8; COLORS_LEN], eff: u8) -> Rgb {
    let i = 21 * eff as usize;
    [table[i], table[i + 1], table[i + 2]]
}

// ---------------------------------------------------------------- kolory

pub fn parse_rgb(s: &str) -> Result<Rgb> {
    let h = s.trim().trim_start_matches('#');
    if h.len() != 6 || !h.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(Error::Invalid(format!("zły kolor '{s}', oczekiwano RRGGBB")));
    }
    let v = u32::from_str_radix(h, 16).unwrap();
    Ok([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

pub fn rgb_hex(c: Rgb) -> String {
    format!("{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

/// Tabela 0x06 jest planarna: bajt k = R, 126+k = G, 252+k = B klawisza k.
pub fn put_key(table: &mut [u8; PERKEY_LEN], k: u8, rgb: Rgb) {
    let k = k as usize;
    assert!(k < PERKEY_SLOTS);
    table[k] = rgb[0];
    table[PERKEY_SLOTS + k] = rgb[1];
    table[2 * PERKEY_SLOTS + k] = rgb[2];
}

// ---------------------------------------------------------------- operacje wysokiego poziomu

/// Wybór koloru efektu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorChoice {
    Keep,
    Single(Rgb),
    Multicolor,
}

/// Wynik zapisu konfiguracji: stan przed, po i ścieżka kopii.
pub struct Applied {
    pub before: Config,
    pub after: Config,
    pub backup: Option<PathBuf>,
}

/// Ustawia efekt (z opcjonalnym natężeniem, prędkością i kolorem) - ta sama sekwencja co program Genesis:
/// odczyt 0x84, zapis 0x04, a przy zmianie koloru zapis tabeli 0x0a.
pub fn apply_effect(
    dev: &Device,
    eff: u8,
    brightness: Option<u8>,
    speed: Option<u8>,
    color: ColorChoice,
) -> Result<Applied> {
    if eff > MAX_EFFECT && eff != CUSTOM_EFFECT {
        return Err(Error::Invalid(format!("numer efektu poza zakresem 0-{MAX_EFFECT}")));
    }
    for (v, what) in [(brightness, "natężenie"), (speed, "prędkość")] {
        if let Some(v) = v {
            if v > 4 {
                return Err(Error::Invalid(format!("{what}: dozwolone 0-4 (tyle pokazuje program Genesis)")));
            }
        }
    }
    let params = has_params(eff);
    if !params && (brightness.is_some() || speed.is_some() || color != ColorChoice::Keep) {
        return Err(Error::Invalid("ten efekt nie ma ustawień natężenia/prędkości/koloru".into()));
    }
    let old = dev.read_cfg()?;
    let mut new = old;
    new[10] = eff;
    new[9] = u8::from(eff == CUSTOM_EFFECT);
    if params {
        let p = pair_idx(eff);
        if let Some(b) = brightness {
            new[p] = b;
        }
        if let Some(s) = speed {
            new[p + 1] = (s << 4) | (new[p + 1] & 0x0F);
        }
        match color {
            ColorChoice::Keep => {}
            ColorChoice::Single(_) => new[p + 1] &= 0xF0,
            ColorChoice::Multicolor => new[p + 1] = (new[p + 1] & 0xF0) | 7,
        }
    }
    let bk = dev.write_cfg(&old, &new, &allowed_bytes(eff))?;
    if let ColorChoice::Single(rgb) = color {
        let mut table = load_colors();
        let i = 21 * eff as usize;
        table[i..i + 3].copy_from_slice(&rgb);
        dev.set_feature(&frame(CMD_WRITE_COLORS, COLORS_LEN, &table))?;
        if !dev.dry_run {
            save_colors(&table)?;
        }
    }
    Ok(Applied { before: old, after: new, backup: bk })
}

/// Włącza tryb Własny i wysyła kolory klawiszy (indeks -> RGB).
pub fn apply_perkey(dev: &Device, keys: &[(u8, Rgb)]) -> Result<Applied> {
    let mut table = [0u8; PERKEY_LEN];
    for &(k, rgb) in keys {
        if k as usize >= PERKEY_SLOTS {
            return Err(Error::Invalid(format!("indeks {k} poza 0-{}", PERKEY_SLOTS - 1)));
        }
        put_key(&mut table, k, rgb);
    }
    let old = dev.read_cfg()?;
    let mut new = old;
    new[9] = 1;
    new[10] = CUSTOM_EFFECT;
    let bk = dev.write_cfg(&old, &new, &[9, 10])?;
    dev.set_feature(&frame(CMD_WRITE_PERKEY, PERKEY_LEN, &table))?;
    Ok(Applied { before: old, after: new, backup: bk })
}

/// Wysyła samą tabelę per-key (bez zmiany konfiguracji) - do szybkiego odświeżania, np. w trybie mapowania.
pub fn send_perkey_table(dev: &Device, table: &[u8; PERKEY_LEN]) -> Result<()> {
    dev.set_feature(&frame(CMD_WRITE_PERKEY, PERKEY_LEN, table))
}

/// Przywraca blok konfiguracji z kopii.
pub fn restore(dev: &Device, saved: &Config) -> Result<Applied> {
    let old = dev.read_cfg()?;
    let bk = dev.write_cfg_any(&old, saved)?;
    Ok(Applied { before: old, after: *saved, backup: bk })
}

#[cfg(test)]
mod tests;
