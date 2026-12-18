//! Ustawienia sprzętowe z bloku konfiguracji i przywracanie ustawień fabrycznych
//! (z nagrań USB programu Genesis, zakładka „Ustawienia ogólne”).
//!
//! Blok konfiguracji (0x84 odczyt / 0x04 zapis):
//! - bajt 3 - debounce: 0-4 (program Genesis pokazuje 1-5 „Stage”),
//! - bajt 22 - „Podwójny klawisz” (filtr przypadkowych podwójnych wciśnięć): 0 = wyłączony,
//!   10-127 = ignoruj ponowne wciśnięcie tego samego klawisza przez tyle ms,
//! - bajt 24 - uśpienie w trybie bezprzewodowym, w jednostkach po 30 s; 0 = wyłączone.
//!
//! Przywrócenie ustawień fabrycznych = cztery strony tabeli klawiszy (0x03, bajt 2 nagłówka =
//! numer strony: 0 - klawisze, 1 - warstwa Fn, 2-3 - puste), odczyt i zapis domyślnego bloku
//! konfiguracji (0x84, 0x04) oraz domyślne kolory efektów (0x0a).

use crate::remap::{default_keymap, CMD_WRITE_KEYMAP, KEYMAP_LEN};
use crate::{
    default_colors, frame, save_colors, Applied, Config, Device, Error, Result, CFG_LEN, CMD_WRITE_COLORS, COLORS_LEN,
};

pub const CFG_DEBOUNCE: usize = 3;
pub const CFG_SLEEP: usize = 24;
pub const CFG_DOUBLE_KEY: usize = 22;
/// Zakres opóźnienia „Podwójnego klawisza” (ms) w programie Genesis.
pub const DOUBLE_KEY_RANGE: std::ops::RangeInclusive<u8> = 10..=127;

/// Czasy uśpienia dostępne w programie Genesis (sekundy).
pub const SLEEP_STEPS: &[u32] = &[30, 60, 90, 120, 180, 240, 300, 600, 900, 1200];

/// Debounce 1-5 (jak w programie Genesis).
pub fn debounce(block: &Config) -> u8 {
    block[CFG_DEBOUNCE].min(4) + 1
}

/// Opóźnienie „Podwójnego klawisza” w ms; None = wyłączony.
pub fn double_key(block: &Config) -> Option<u8> {
    (block[CFG_DOUBLE_KEY] != 0).then_some(block[CFG_DOUBLE_KEY])
}

/// Czas uśpienia w sekundach; None = wyłączone.
pub fn sleep(block: &Config) -> Option<u32> {
    (block[CFG_SLEEP] != 0).then(|| u32::from(block[CFG_SLEEP]) * 30)
}

/// „30s”, „2m”, „90s”, „1.5m”, „off” -> sekundy (None = wyłączone). Tylko wartości z programu Genesis.
pub fn parse_sleep(s: &str) -> Result<Option<u32>> {
    let t = s.trim().to_lowercase().replace(',', ".");
    if matches!(t.as_str(), "off" | "0" | "wyl" | "wył" | "never") {
        return Ok(None);
    }
    let secs = if let Some(v) = t.strip_suffix("min").or_else(|| t.strip_suffix('m')) {
        v.trim().parse::<f32>().ok().map(|m| (m * 60.0).round() as u32)
    } else {
        t.strip_suffix("sec").or_else(|| t.strip_suffix('s')).unwrap_or(&t).trim().parse::<u32>().ok()
    };
    match secs {
        Some(v) if SLEEP_STEPS.contains(&v) => Ok(Some(v)),
        _ => Err(Error::Invalid(format!(
            "Uśpienie: off albo {}",
            SLEEP_STEPS.iter().map(|&v| sleep_text(Some(v))).collect::<Vec<_>>().join(", ")
        ))),
    }
}

pub fn sleep_text(v: Option<u32>) -> String {
    match v {
        None => "off".into(),
        Some(s) if s % 60 == 0 => format!("{}m", s / 60),
        Some(s) => format!("{s}s"),
    }
}

/// Zmiany ustawień sprzętowych; None = bez zmian, Some(None) = wyłącz.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HwChange {
    /// 1-5
    pub debounce: Option<u8>,
    /// sekundy z SLEEP_STEPS
    pub sleep: Option<Option<u32>>,
    /// ms 10-127
    pub double_key: Option<Option<u8>>,
}

/// Zmienia wybrane ustawienia. Zmienia tylko bajty 3, 22 i 24 bloku konfiguracji.
pub fn apply(dev: &Device, change: HwChange) -> Result<Applied> {
    let HwChange { debounce, sleep, double_key } = change;
    if let Some(Some(ms)) = double_key {
        if !DOUBLE_KEY_RANGE.contains(&ms) {
            return Err(Error::Invalid("Podwójny klawisz: opóźnienie 10-127 ms.".into()));
        }
    }
    if let Some(d) = debounce {
        if !(1..=5).contains(&d) {
            return Err(Error::Invalid("Debounce: 1-5".into()));
        }
    }
    if let Some(Some(s)) = sleep {
        if !SLEEP_STEPS.contains(&s) {
            return Err(Error::Invalid(format!("Uśpienie: {s} s nie występuje w programie Genesis.")));
        }
    }
    let old = dev.read_cfg()?;
    let mut new = old;
    if let Some(d) = debounce {
        new[CFG_DEBOUNCE] = d - 1;
    }
    if let Some(s) = sleep {
        new[CFG_SLEEP] = s.map_or(0, |v| (v / 30) as u8);
    }
    if let Some(d) = double_key {
        new[CFG_DOUBLE_KEY] = d.unwrap_or(0);
    }
    let bk = dev.write_cfg(&old, &new, &[CFG_DEBOUNCE, CFG_DOUBLE_KEY, CFG_SLEEP])?;
    Ok(Applied { before: old, after: new, backup: bk })
}

/// Warstwa Fn (strona 1 tabeli klawiszy) - fabryczna.
const FN_LAYER_HEX: &str = concat!(
    "070000040000000000000000000000000000000000000000000000000700000500000000000000000000000007000001",
    "0200007007000006070000000000000000000000000000000200006f0700000700000000000000000000000000000000",
    "0008002b07000008000000000000000000000000000000000004002b00000000000000000700000a0000000000000000",
    "020000b60000000000000000000000000000000000000000020000cd0000000000000000000000000000000000000000",
    "020000b50809200000000000000000000000000000000000020000e20807000000000000000000000000000000000000",
    "020000ea0000000000000000000000000000000000000000020000e90000000000000000000000000000000000000000",
    "020002210000000000000000000000000000000000000000070000130700000b000000000700000c0000000000000000",
    "000000000800000008020000000000000000000008040200000000000000000000000000000000000803010008030200",
    "000000000000000000000000000000000000000008040100000000000000000000000000000000000000000000000000",
    "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000005aa5",
);

/// Domyślny blok konfiguracji (zapisywany przy przywracaniu ustawień fabrycznych).
const DEFAULT_CFG_HEX: &str = concat!(
    "000383010000040407000b200000000000000100040400ff040000000000000000000000000000000000000000000000",
    "0000000000000000ffff0447044704470447044704470447044704470447044704470447044704470447044704470437",
    "0437074707470744074407440744074407440744040404040404040404045aa5",
);

fn from_hex<const N: usize>(hex: &str) -> [u8; N] {
    let mut t = [0u8; N];
    for (i, b) in (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0)).enumerate() {
        if i < N {
            t[i] = b;
        }
    }
    t
}

pub fn fn_layer() -> [u8; KEYMAP_LEN] {
    let mut t: [u8; KEYMAP_LEN] = from_hex(FN_LAYER_HEX);
    t[KEYMAP_LEN - 2..].copy_from_slice(&crate::TRAILER);
    t
}

pub fn default_cfg() -> Config {
    let mut t: Config = from_hex(DEFAULT_CFG_HEX);
    t[CFG_LEN - 2..].copy_from_slice(&crate::TRAILER);
    t
}

fn keymap_page(page: u8, table: &[u8; KEYMAP_LEN]) -> [u8; crate::FRAME_LEN] {
    let mut f = frame(CMD_WRITE_KEYMAP, KEYMAP_LEN, table);
    f[2] = page;
    f
}

/// Przywraca ustawienia fabryczne - te same ramki i w tej samej kolejności co program Genesis.
/// Kasuje też lokalne przemapowanie, makra i kopię kolorów efektów.
pub fn factory_reset(dev: &Device) -> Result<Applied> {
    let mut empty = [0u8; KEYMAP_LEN];
    empty[KEYMAP_LEN - 2..].copy_from_slice(&crate::TRAILER);
    dev.set_feature(&keymap_page(0, &default_keymap()))?;
    dev.set_feature(&keymap_page(1, &fn_layer()))?;
    dev.set_feature(&keymap_page(2, &empty))?;
    dev.set_feature(&keymap_page(3, &empty))?;
    let old = dev.read_cfg()?;
    let new = default_cfg();
    let bk = dev.write_cfg_any(&old, &new)?;
    let colors = default_colors();
    dev.set_feature(&frame(CMD_WRITE_COLORS, COLORS_LEN, &colors))?;
    if !dev.dry_run {
        let _ = save_colors(&colors);
        let _ = crate::remap::save_changes(&Default::default());
        let _ = crate::remap::save_macros(&Default::default());
    }
    Ok(Applied { before: old, after: new, backup: bk })
}
