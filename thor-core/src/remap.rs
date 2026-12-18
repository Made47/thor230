//! Przemapowanie klawiszy i makra (z nagrań USB programu Genesis).
//!
//! Tabela klawiszy - polecenie 0x03, 512 bajtów: 128 pozycji po 4 bajty, indeks jak przy
//! podświetleniu (6 * kolumna + wiersz), na końcu 5A A5. Pozycja = [typ, b1, b2, b3]:
//!
//! | typ | znaczenie | bajty |
//! |---|---|---|
//! | 0x00 | klawisz | b1 = modyfikatory (bity HID: 01 LCtrl, 02 LShift, 04 LAlt, 08 LWin, 10 RCtrl, 20 RShift, 40 RAlt, 80 RWin), b3 = kod HID; 00 00 00 00 = wyłączony |
//! | 0x01 | przycisk myszy | b1 = przyciski (01 lewy), b2 = 01 |
//! | 0x02 | multimedia | b2:b3 = kod Consumer Control (np. 00 E9 = głośniej) |
//! | 0x03 | makro | b1 = numer makra, b2 = liczba powtórzeń |
//! | 0x0D | Fn | - |
//!
//! Makro - polecenie 0x05: `04 00`, długość reszty (u16 LE), długość nazwy w bajtach, nazwa
//! (UTF-16 LE), potem zdarzenia po 4 bajty: [0x00 wciśnięcie / 0x80 puszczenie, opóźnienie po
//! zdarzeniu w ms (u16 BE), kod HID].
//!
//! Klawiatury nie da się odpytać o tabelę (program Genesis też tego nie robi) - zawsze wysyłamy
//! całą tabelę: domyślną z nagrania plus zmiany zapisane w `<config>/keymap.json` i `macros.json`.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::keymap::{key_index, KEYMAP};
use crate::{config_dir, frame, Device, Error, Result};

pub const CMD_WRITE_KEYMAP: u8 = 0x03;
pub const CMD_WRITE_MACRO: u8 = 0x05;
pub const KEYMAP_LEN: usize = 512;
/// Ile makr potrafimy zapisać. Nagrania pokazują tylko makro nr 1 (numer kolejnych slotów w
/// ramce 0x05 nie jest jeszcze znany).
pub const MACRO_SLOTS: u8 = 1;
pub const MAX_MACRO_EVENTS: usize = 100;
pub const MAX_MACRO_NAME: usize = 30;

/// Domyślna tabela klawiszy (nagranie programu Genesis po przywróceniu ustawień).
const DEFAULT_KEYMAP_HEX: &str = concat!(
    "00000029000000350000002b000000390002000000010000000000000000001e00000014000000040000001d00080000",
    "0000003a0000001f0000001a000000160000001b000400000000003b0000002000000008000000070000000600000000",
    "0000003c00000021000000150000000900000019000000000000003d00000022000000170000000a000000050000002c",
    "0000003e000000230000001c0000000b00000011000000000000003f00000024000000180000000d0000001000000000",
    "00000040000000250000000c0000000e00000036004000000000004100000026000000120000000f000000370d000000",
    "000000420000002700000013000000330000003800000065000000430000002d0000002f000000340000000000000000",
    "000000440000002e00000030000000000000000000000000000000450000002a00000031000000280020000000100000",
    "00000046000000490000004c000000000000000000000050000000470000004a0000004d000000000000005200000051",
    "000000480000004b0000004e00000000000000000000004f",
);

/// Domyślna tabela: 512 bajtów, na końcu 5A A5.
pub fn default_keymap() -> [u8; KEYMAP_LEN] {
    let hex: String = DEFAULT_KEYMAP_HEX.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    let mut t = [0u8; KEYMAP_LEN];
    for (i, b) in (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0)).enumerate() {
        if i < KEYMAP_LEN - 2 {
            t[i] = b;
        }
    }
    t[KEYMAP_LEN - 2] = 0x5A;
    t[KEYMAP_LEN - 1] = 0xA5;
    t
}

/// Modyfikatory: nazwa, bit w masce (tabela klawiszy), kod HID (zdarzenia makr).
pub const MODIFIERS: &[(&str, u8, u8)] = &[
    ("LEFTCTRL", 0x01, 0xE0),
    ("LEFTSHIFT", 0x02, 0xE1),
    ("LEFTALT", 0x04, 0xE2),
    ("LEFTMETA", 0x08, 0xE3),
    ("RIGHTCTRL", 0x10, 0xE4),
    ("RIGHTSHIFT", 0x20, 0xE5),
    ("RIGHTALT", 0x40, 0xE6),
    ("RIGHTMETA", 0x80, 0xE7),
];

/// Krótkie nazwy modyfikatorów w kombinacjach („ctrl+c”).
const MOD_ALIASES: &[(&str, u8)] = &[
    ("CTRL", 0x01),
    ("SHIFT", 0x02),
    ("ALT", 0x04),
    ("WIN", 0x08),
    ("META", 0x08),
    ("SUPER", 0x08),
    ("ALTGR", 0x40),
];

/// Klawisze multimedialne (Consumer Control). Potwierdzony nagraniem: VOLUP.
pub const MEDIA: &[(&str, u16)] = &[
    ("VOLUP", 0x00E9),
    ("VOLDOWN", 0x00EA),
    ("MUTE", 0x00E2),
    ("PLAYPAUSE", 0x00CD),
    ("STOP", 0x00B7),
    ("NEXT", 0x00B5),
    ("PREV", 0x00B6),
    ("MAIL", 0x018A),
    ("CALC", 0x0192),
    ("BROWSER", 0x0196),
    ("COMPUTER", 0x0194),
    ("WWWHOME", 0x0223),
    ("WWWSEARCH", 0x0221),
];

/// Przyciski myszy. Potwierdzony nagraniem: LEFT.
pub const MOUSE: &[(&str, u8)] = &[("LEFT", 0x01), ("RIGHT", 0x02), ("MIDDLE", 0x04), ("BACK", 0x08), ("FORWARD", 0x10)];

/// Kod HID klawisza (z domyślnej tabeli: nazwa klawisza Thor 230 -> to, co wysyła).
/// Modyfikatory dają swoje kody E0-E7.
pub fn usage_of(name: &str) -> Option<u8> {
    let up = name.trim().to_uppercase();
    if let Some(&(_, _, code)) = MODIFIERS.iter().find(|m| m.0 == up) {
        return Some(code);
    }
    let i = key_index(&up)? as usize;
    let t = default_keymap();
    let e = &t[4 * i..4 * i + 4];
    (e[0] == 0 && e[1] == 0 && e[3] != 0).then_some(e[3])
}

/// Nazwa klawisza dla kodu HID (odwrotność `usage_of`).
pub fn name_of_usage(code: u8) -> Option<&'static str> {
    if let Some(m) = MODIFIERS.iter().find(|m| m.2 == code) {
        return Some(m.0);
    }
    let t = default_keymap();
    KEYMAP.iter().find(|&&(_, i)| {
        let e = &t[4 * i as usize..4 * i as usize + 4];
        e[0] == 0 && e[1] == 0 && e[3] == code
    }).map(|&(n, _)| n)
}

/// Co robi klawisz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// zachowanie fabryczne
    Default,
    /// klawisz wyłączony
    Disabled,
    /// klawisz z modyfikatorami (sam modyfikator: code = 0)
    Key { mods: u8, code: u8 },
    Media(u16),
    Mouse(u8),
    Macro { id: u8, repeat: u8 },
    Fn,
}

impl Action {
    pub fn to_bytes(self) -> Option<[u8; 4]> {
        Some(match self {
            Action::Default => return None,
            Action::Disabled => [0, 0, 0, 0],
            Action::Key { mods, code } => [0, mods, 0, code],
            Action::Media(u) => [0x02, 0, (u >> 8) as u8, u as u8],
            Action::Mouse(b) => [0x01, b, 0x01, 0],
            Action::Macro { id, repeat } => [0x03, id, repeat.max(1), 0],
            Action::Fn => [0x0D, 0, 0, 0],
        })
    }

    pub fn from_bytes(e: [u8; 4]) -> Action {
        match e[0] {
            0x00 if e == [0, 0, 0, 0] => Action::Disabled,
            0x00 => Action::Key { mods: e[1], code: e[3] },
            0x01 => Action::Mouse(e[1]),
            0x02 => Action::Media(u16::from(e[2]) << 8 | u16::from(e[3])),
            0x03 => Action::Macro { id: e[1], repeat: e[2] },
            0x0D => Action::Fn,
            _ => Action::Key { mods: e[1], code: e[3] },
        }
    }
}

/// Zapis tekstowy (do plików i wiersza poleceń):
/// `default`, `off`, `A`, `ctrl+shift+ESC`, `leftshift`, `media:volup`, `mouse:left`,
/// `macro:1`, `macro:1x3`, `fn`.
impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Action::Default => write!(f, "default"),
            Action::Disabled => write!(f, "off"),
            Action::Fn => write!(f, "fn"),
            Action::Key { mods, code } => {
                let mut parts: Vec<String> = vec![];
                if code == 0 {
                    // sam modyfikator (lub kilka)
                    for &(n, bit, _) in MODIFIERS {
                        if mods & bit != 0 {
                            parts.push(n.to_string());
                        }
                    }
                } else {
                    for &(n, bit) in &[("CTRL", 0x01u8), ("SHIFT", 0x02), ("ALT", 0x04), ("WIN", 0x08)] {
                        if mods & (bit | bit << 4) != 0 {
                            parts.push(n.to_string());
                        }
                    }
                    parts.push(name_of_usage(code).map(str::to_string).unwrap_or_else(|| format!("0x{code:02X}")));
                }
                write!(f, "{}", parts.join("+"))
            }
            Action::Media(u) => match MEDIA.iter().find(|m| m.1 == u) {
                Some(m) => write!(f, "media:{}", m.0.to_lowercase()),
                None => write!(f, "media:0x{u:04X}"),
            },
            Action::Mouse(b) => match MOUSE.iter().find(|m| m.1 == b) {
                Some(m) => write!(f, "mouse:{}", m.0.to_lowercase()),
                None => write!(f, "mouse:0x{b:02X}"),
            },
            Action::Macro { id, repeat } if repeat > 1 => write!(f, "macro:{id}x{repeat}"),
            Action::Macro { id, .. } => write!(f, "macro:{id}"),
        }
    }
}

fn parse_num(s: &str) -> Option<u32> {
    let s = s.trim();
    match s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        Some(h) => u32::from_str_radix(h, 16).ok(),
        None => s.parse().ok(),
    }
}

impl FromStr for Action {
    type Err = Error;

    fn from_str(s: &str) -> Result<Action> {
        let bad = || Error::Invalid(format!("Nieznana akcja „{s}”. Przykłady: A, ctrl+c, off, default, media:volup, mouse:left, macro:1, fn"));
        let t = s.trim();
        let low = t.to_lowercase();
        match low.as_str() {
            "default" | "domyslny" | "domyślny" | "reset" => return Ok(Action::Default),
            "off" | "none" | "disabled" | "wylacz" | "wyłącz" => return Ok(Action::Disabled),
            "fn" => return Ok(Action::Fn),
            _ => {}
        }
        if let Some(v) = low.strip_prefix("media:") {
            let up = v.to_uppercase();
            return MEDIA
                .iter()
                .find(|m| m.0 == up)
                .map(|m| Action::Media(m.1))
                .or_else(|| parse_num(v).filter(|&n| n <= 0xFFFF).map(|n| Action::Media(n as u16)))
                .ok_or_else(bad);
        }
        if let Some(v) = low.strip_prefix("mouse:") {
            let up = v.to_uppercase();
            return MOUSE
                .iter()
                .find(|m| m.0 == up)
                .map(|m| Action::Mouse(m.1))
                .or_else(|| parse_num(v).filter(|&n| (1..=0xFF).contains(&n)).map(|n| Action::Mouse(n as u8)))
                .ok_or_else(bad);
        }
        if let Some(v) = low.strip_prefix("macro:") {
            let (id, rep) = v.split_once('x').unwrap_or((v, "1"));
            let id = parse_num(id).filter(|&n| (1..=u32::from(MACRO_SLOTS)).contains(&n));
            let rep = parse_num(rep).filter(|&n| (1..=255).contains(&n));
            return match (id, rep) {
                (Some(i), Some(r)) => Ok(Action::Macro { id: i as u8, repeat: r as u8 }),
                (None, _) => Err(Error::Invalid("Na razie obsługiwane jest tylko makro nr 1.".into())),
                _ => Err(Error::Invalid("Powtórzenia makra: 1-255.".into())),
            };
        }
        // kombinacja: [modyfikatory+]KLAWISZ albo same modyfikatory
        let mut mods = 0u8;
        let mut code = 0u8;
        let parts: Vec<&str> = t.split('+').map(str::trim).collect();
        for (i, p) in parts.iter().enumerate() {
            let up = p.to_uppercase();
            if up.is_empty() {
                return Err(bad());
            }
            let last = i == parts.len() - 1;
            if let Some(&(_, bit)) = MOD_ALIASES.iter().find(|m| m.0 == up) {
                mods |= bit;
                continue;
            }
            if let Some(&(_, bit, _)) = MODIFIERS.iter().find(|m| m.0 == up) {
                mods |= bit;
                continue;
            }
            if !last {
                return Err(bad());
            }
            code = usage_of(&up)
                .or_else(|| crate::keymap::ALIASES.iter().find(|a| a.0.eq_ignore_ascii_case(&up)).and_then(|a| usage_of(a.1)))
                .or_else(|| parse_num(p).filter(|&n| (1..=0xFF).contains(&n)).map(|n| n as u8))
                .ok_or_else(bad)?;
        }
        if mods == 0 && code == 0 {
            return Err(bad());
        }
        Ok(Action::Key { mods, code })
    }
}

/// Akcja klawisza w domyślnej tabeli.
pub fn default_action(index: u8) -> Action {
    let t = default_keymap();
    let i = index as usize;
    Action::from_bytes([t[4 * i], t[4 * i + 1], t[4 * i + 2], t[4 * i + 3]])
}

/// Tabela do wysłania: domyślna + zmiany (nazwa klawisza -> akcja).
pub fn build_keymap(changes: &BTreeMap<String, Action>) -> Result<[u8; KEYMAP_LEN]> {
    let mut t = default_keymap();
    for (name, a) in changes {
        let i = key_index(name).ok_or_else(|| Error::Invalid(format!("Nieznany klawisz „{name}”.")))? as usize;
        if let Some(b) = a.to_bytes() {
            t[4 * i..4 * i + 4].copy_from_slice(&b);
        }
    }
    Ok(t)
}

// ---------------------------------------------------------------- makra

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroEvent {
    /// nazwa klawisza (jak w `thorctl keys`, także LEFTCTRL…)
    pub key: KeyName,
    /// true = wciśnięcie, false = puszczenie
    pub down: bool,
    /// opóźnienie po zdarzeniu (ms)
    pub delay: u16,
}

/// Nazwa klawisza przechowywana jako kod HID (serializowana jako nazwa).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyName(pub u8);

impl Serialize for KeyName {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        match name_of_usage(self.0) {
            Some(n) => s.serialize_str(n),
            None => s.serialize_str(&format!("0x{:02X}", self.0)),
        }
    }
}

impl<'de> Deserialize<'de> for KeyName {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        usage_of(&s)
            .or_else(|| parse_num(&s).filter(|&n| (1..=0xFF).contains(&n)).map(|n| n as u8))
            .map(KeyName)
            .ok_or_else(|| serde::de::Error::custom(format!("nieznany klawisz {s}")))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Macro {
    pub name: String,
    pub events: Vec<MacroEvent>,
}

impl Macro {
    pub fn validate(&self) -> Result<()> {
        if self.name.chars().count() > MAX_MACRO_NAME {
            return Err(Error::Invalid(format!("Nazwa makra: najwyżej {MAX_MACRO_NAME} znaków.")));
        }
        if self.events.len() > MAX_MACRO_EVENTS {
            return Err(Error::Invalid(format!("Makro: najwyżej {MAX_MACRO_EVENTS} zdarzeń.")));
        }
        Ok(())
    }

    /// Dane ramki 0x05.
    pub fn encode(&self) -> Result<Vec<u8>> {
        self.validate()?;
        let name: Vec<u8> = self.name.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let mut body = vec![name.len() as u8];
        body.extend_from_slice(&name);
        for e in &self.events {
            body.push(if e.down { 0x00 } else { 0x80 });
            body.extend_from_slice(&e.delay.to_be_bytes());
            body.push(e.key.0);
        }
        let mut out = vec![0x04, 0x00];
        out.extend_from_slice(&(body.len() as u16).to_le_bytes());
        out.extend_from_slice(&body);
        Ok(out)
    }

    /// Makro z sekwencji: `A B C` (stuknięcia), `+CTRL C -CTRL` (wciśnij / puść),
    /// `100ms` (dłuższa pauza po poprzednim zdarzeniu). `delay` - pauza po każdym zdarzeniu.
    pub fn from_sequence(name: &str, seq: &str, delay: u16) -> Result<Macro> {
        let mut events: Vec<MacroEvent> = vec![];
        for tok in seq.split_whitespace() {
            let low = tok.to_lowercase();
            if let Some(ms) = low.strip_suffix("ms") {
                let ms: u16 = ms.parse().map_err(|_| Error::Invalid(format!("„{tok}”: pauza w ms, np. 100ms")))?;
                let last = events.last_mut().ok_or_else(|| Error::Invalid("Pauza nie może być pierwsza.".into()))?;
                last.delay = ms;
                continue;
            }
            let (kind, key) = match tok.as_bytes()[0] {
                b'+' => (Some(true), &tok[1..]),
                b'-' => (Some(false), &tok[1..]),
                _ => (None, tok),
            };
            let up = key.to_uppercase();
            let code = MOD_ALIASES
                .iter()
                .find(|m| m.0 == up)
                .and_then(|m| MODIFIERS.iter().find(|x| x.1 == m.1).map(|x| x.2))
                .or_else(|| usage_of(&up))
                .ok_or_else(|| Error::Invalid(format!("Nieznany klawisz „{key}”.")))?;
            match kind {
                Some(down) => events.push(MacroEvent { key: KeyName(code), down, delay }),
                None => {
                    events.push(MacroEvent { key: KeyName(code), down: true, delay });
                    events.push(MacroEvent { key: KeyName(code), down: false, delay });
                }
            }
        }
        let m = Macro { name: name.trim().to_string(), events };
        m.validate()?;
        Ok(m)
    }

    /// Zapis tekstowy (odwrotność `from_sequence`, każde zdarzenie osobno).
    pub fn sequence(&self) -> String {
        self.events
            .iter()
            .map(|e| {
                let n = name_of_usage(e.key.0).map(str::to_string).unwrap_or_else(|| format!("0x{:02X}", e.key.0));
                format!("{}{n} {}ms", if e.down { "+" } else { "-" }, e.delay)
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

// ---------------------------------------------------------------- stan w plikach

fn keymap_file() -> std::path::PathBuf {
    config_dir().join("keymap.json")
}

fn macros_file() -> std::path::PathBuf {
    config_dir().join("macros.json")
}

/// Zmienione klawisze (bez wpisów „default”).
pub fn load_changes() -> BTreeMap<String, Action> {
    let raw: BTreeMap<String, String> =
        fs::read_to_string(keymap_file()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    raw.into_iter()
        .filter_map(|(k, v)| {
            let k = k.to_uppercase();
            key_index(&k)?;
            let a: Action = v.parse().ok()?;
            (a != Action::Default).then_some((k, a))
        })
        .collect()
}

pub fn save_changes(changes: &BTreeMap<String, Action>) -> Result<()> {
    fs::create_dir_all(config_dir())?;
    let raw: BTreeMap<&String, String> =
        changes.iter().filter(|(_, a)| **a != Action::Default).map(|(k, a)| (k, a.to_string())).collect();
    fs::write(keymap_file(), serde_json::to_string_pretty(&raw).unwrap_or_default())?;
    Ok(())
}

/// Makra (numer -> makro).
pub fn load_macros() -> BTreeMap<u8, Macro> {
    let raw: BTreeMap<String, Macro> =
        fs::read_to_string(macros_file()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    raw.into_iter()
        .filter_map(|(k, m)| {
            let id: u8 = k.parse().ok()?;
            ((1..=MACRO_SLOTS).contains(&id) && m.validate().is_ok()).then_some((id, m))
        })
        .collect()
}

pub fn save_macros(macros: &BTreeMap<u8, Macro>) -> Result<()> {
    fs::create_dir_all(config_dir())?;
    let raw: BTreeMap<String, &Macro> = macros.iter().map(|(k, m)| (k.to_string(), m)).collect();
    fs::write(macros_file(), serde_json::to_string_pretty(&raw).unwrap_or_default())?;
    Ok(())
}

/// Wysyła tabelę klawiszy (i makra) do klawiatury - ta sama kolejność co program Genesis:
/// najpierw 0x03, potem 0x05 dla makra, które jest gdzieś przypisane.
pub fn apply(dev: &Device, changes: &BTreeMap<String, Action>, macros: &BTreeMap<u8, Macro>) -> Result<()> {
    for (k, a) in changes {
        if let Action::Macro { id, .. } = a {
            if !macros.contains_key(id) {
                return Err(Error::Invalid(format!("Klawisz {k}: makro {id} nie istnieje.")));
            }
        }
    }
    let table = build_keymap(changes)?;
    dev.set_feature(&frame(CMD_WRITE_KEYMAP, KEYMAP_LEN, &table))?;
    let used: std::collections::BTreeSet<u8> = changes
        .values()
        .filter_map(|a| if let Action::Macro { id, .. } = a { Some(*id) } else { None })
        .collect();
    for id in used {
        let data = macros[&id].encode()?;
        dev.set_feature(&frame(CMD_WRITE_MACRO, data.len(), &data))?;
    }
    Ok(())
}
