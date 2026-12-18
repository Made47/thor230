//! Mapa klawiszy: nazwa (jak w evdev, bez KEY_) -> indeks matrycy (6·kolumna + rząd).
//! Odczytana trybem `map`; FN nie wysyła kodu do systemu, pozycja 59 potwierdzona na klawiaturze.

use crate::{Error, Result, PERKEY_SLOTS};

pub const KEYMAP: &[(&str, u8)] = &[
    ("ESC", 0), ("GRAVE", 1), ("TAB", 2), ("CAPSLOCK", 3), ("LEFTSHIFT", 4), ("LEFTCTRL", 5),
    ("1", 7), ("Q", 8), ("A", 9), ("Z", 10), ("LEFTMETA", 11), ("F1", 12),
    ("2", 13), ("W", 14), ("S", 15), ("X", 16), ("LEFTALT", 17), ("F2", 18),
    ("3", 19), ("E", 20), ("D", 21), ("C", 22), ("F3", 24), ("4", 25),
    ("R", 26), ("F", 27), ("V", 28), ("F4", 30), ("5", 31), ("T", 32),
    ("G", 33), ("B", 34), ("SPACE", 35), ("F5", 36), ("6", 37), ("Y", 38),
    ("H", 39), ("N", 40), ("F6", 42), ("7", 43), ("U", 44), ("J", 45),
    ("M", 46), ("F7", 48), ("8", 49), ("I", 50), ("K", 51), ("COMMA", 52),
    ("RIGHTALT", 53), ("F8", 54), ("9", 55), ("O", 56), ("L", 57), ("DOT", 58),
    ("FN", 59), ("F9", 60), ("0", 61), ("P", 62), ("SEMICOLON", 63), ("SLASH", 64),
    ("COMPOSE", 65), ("F10", 66), ("MINUS", 67), ("LEFTBRACE", 68), ("APOSTROPHE", 69), ("F11", 72),
    ("EQUAL", 73), ("RIGHTBRACE", 74), ("F12", 78), ("BACKSPACE", 79), ("BACKSLASH", 80), ("ENTER", 81),
    ("RIGHTSHIFT", 82), ("RIGHTCTRL", 83), ("SYSRQ", 84), ("INSERT", 85), ("DELETE", 86), ("LEFT", 89),
    ("SCROLLLOCK", 90), ("HOME", 91), ("END", 92), ("UP", 94), ("DOWN", 95), ("PAUSE", 96),
    ("PAGEUP", 97), ("PAGEDOWN", 98), ("RIGHT", 101),
];

pub const ALIASES: &[(&str, &str)] = &[
    ("LCTRL", "LEFTCTRL"), ("RCTRL", "RIGHTCTRL"), ("LSHIFT", "LEFTSHIFT"), ("RSHIFT", "RIGHTSHIFT"),
    ("LALT", "LEFTALT"), ("RALT", "RIGHTALT"), ("WIN", "LEFTMETA"), ("LWIN", "LEFTMETA"), ("MENU", "COMPOSE"),
    ("PRTSC", "SYSRQ"), ("PRINT", "SYSRQ"), ("SCRLK", "SCROLLLOCK"), ("INS", "INSERT"), ("DEL", "DELETE"),
    ("PGUP", "PAGEUP"), ("PGDN", "PAGEDOWN"), ("BKSP", "BACKSPACE"), ("CAPS", "CAPSLOCK"), ("~", "GRAVE"),
];

pub const GROUPS: &[(&str, &[&str])] = &[
    ("ALL", &[]), // wszystkie klawisze z KEYMAP
    ("WASD", &["W", "A", "S", "D"]),
    ("ARROWS", &["UP", "DOWN", "LEFT", "RIGHT"]),
    ("FROW", &["F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12"]),
    ("DIGITS", &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]),
    ("LETTERS", &["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R",
                  "S", "T", "U", "V", "W", "X", "Y", "Z"]),
    ("MODS", &["LEFTCTRL", "LEFTSHIFT", "LEFTALT", "LEFTMETA", "RIGHTCTRL", "RIGHTSHIFT", "RIGHTALT", "FN"]),
    ("NAV", &["INSERT", "HOME", "PAGEUP", "DELETE", "END", "PAGEDOWN"]),
];

pub fn key_index(name: &str) -> Option<u8> {
    KEYMAP.iter().find(|(n, _)| *n == name).map(|&(_, i)| i)
}

pub fn group_keys(group: &str) -> Option<Vec<&'static str>> {
    let g = GROUPS.iter().find(|(n, _)| *n == group)?;
    if g.0 == "ALL" {
        Some(KEYMAP.iter().map(|(n, _)| *n).collect())
    } else {
        Some(g.1.to_vec())
    }
}

/// Nazwa klawisza / grupy / indeks -> lista indeksów matrycy.
pub fn resolve_keys(name: &str) -> Result<Vec<u8>> {
    let up = name.trim().to_uppercase();
    let n = up.strip_prefix("KEY_").unwrap_or(&up);
    let n = ALIASES.iter().find(|(a, _)| *a == n).map(|&(_, t)| t).unwrap_or(n);
    if let Some(keys) = group_keys(n) {
        return Ok(keys.iter().filter_map(|k| key_index(k)).collect());
    }
    if let Some(i) = key_index(n) {
        return Ok(vec![i]);
    }
    let parsed = if let Some(h) = n.strip_prefix("0X") { u8::from_str_radix(h, 16).ok() } else { n.parse::<u8>().ok() };
    match parsed {
        Some(i) if (i as usize) < PERKEY_SLOTS => Ok(vec![i]),
        Some(i) => Err(Error::Invalid(format!("indeks {i} poza 0-{}", PERKEY_SLOTS - 1))),
        None => Err(Error::Invalid(format!(
            "Nieznany klawisz/grupa '{name}'. Grupy: {}",
            GROUPS.iter().map(|g| g.0).collect::<Vec<_>>().join(", ")
        ))),
    }
}

/// Klawisz na rysunku klawiatury TKL (jednostki = szerokość zwykłego klawisza).
#[derive(Debug, Clone, Copy)]
pub struct Key {
    pub name: &'static str,
    pub label: &'static str,
    pub x: f32,
    pub y: f32,
    pub w: f32,
}

const fn k(name: &'static str, label: &'static str, x: f32, y: f32, w: f32) -> Key {
    Key { name, label, x, y, w }
}

pub const LAYOUT: &[Key] = &[
    k("ESC", "Esc", 0.0, 0.0, 1.0),
    k("F1", "F1", 2.0, 0.0, 1.0), k("F2", "F2", 3.0, 0.0, 1.0), k("F3", "F3", 4.0, 0.0, 1.0), k("F4", "F4", 5.0, 0.0, 1.0),
    k("F5", "F5", 6.5, 0.0, 1.0), k("F6", "F6", 7.5, 0.0, 1.0), k("F7", "F7", 8.5, 0.0, 1.0), k("F8", "F8", 9.5, 0.0, 1.0),
    k("F9", "F9", 11.0, 0.0, 1.0), k("F10", "F10", 12.0, 0.0, 1.0), k("F11", "F11", 13.0, 0.0, 1.0), k("F12", "F12", 14.0, 0.0, 1.0),
    k("SYSRQ", "PrtSc", 15.25, 0.0, 1.0), k("SCROLLLOCK", "ScrLk", 16.25, 0.0, 1.0), k("PAUSE", "Pause", 17.25, 0.0, 1.0),
    // rząd cyfr
    k("GRAVE", "`", 0.0, 1.25, 1.0), k("1", "1", 1.0, 1.25, 1.0), k("2", "2", 2.0, 1.25, 1.0), k("3", "3", 3.0, 1.25, 1.0),
    k("4", "4", 4.0, 1.25, 1.0), k("5", "5", 5.0, 1.25, 1.0), k("6", "6", 6.0, 1.25, 1.0), k("7", "7", 7.0, 1.25, 1.0),
    k("8", "8", 8.0, 1.25, 1.0), k("9", "9", 9.0, 1.25, 1.0), k("0", "0", 10.0, 1.25, 1.0), k("MINUS", "-", 11.0, 1.25, 1.0),
    k("EQUAL", "=", 12.0, 1.25, 1.0), k("BACKSPACE", "Bksp", 13.0, 1.25, 2.0),
    k("INSERT", "Ins", 15.25, 1.25, 1.0), k("HOME", "Home", 16.25, 1.25, 1.0), k("PAGEUP", "PgUp", 17.25, 1.25, 1.0),
    // QWERTY
    k("TAB", "Tab", 0.0, 2.25, 1.5), k("Q", "Q", 1.5, 2.25, 1.0), k("W", "W", 2.5, 2.25, 1.0), k("E", "E", 3.5, 2.25, 1.0),
    k("R", "R", 4.5, 2.25, 1.0), k("T", "T", 5.5, 2.25, 1.0), k("Y", "Y", 6.5, 2.25, 1.0), k("U", "U", 7.5, 2.25, 1.0),
    k("I", "I", 8.5, 2.25, 1.0), k("O", "O", 9.5, 2.25, 1.0), k("P", "P", 10.5, 2.25, 1.0), k("LEFTBRACE", "[", 11.5, 2.25, 1.0),
    k("RIGHTBRACE", "]", 12.5, 2.25, 1.0), k("BACKSLASH", "\\", 13.5, 2.25, 1.5),
    k("DELETE", "Del", 15.25, 2.25, 1.0), k("END", "End", 16.25, 2.25, 1.0), k("PAGEDOWN", "PgDn", 17.25, 2.25, 1.0),
    // ASDF
    k("CAPSLOCK", "Caps", 0.0, 3.25, 1.75), k("A", "A", 1.75, 3.25, 1.0), k("S", "S", 2.75, 3.25, 1.0), k("D", "D", 3.75, 3.25, 1.0),
    k("F", "F", 4.75, 3.25, 1.0), k("G", "G", 5.75, 3.25, 1.0), k("H", "H", 6.75, 3.25, 1.0), k("J", "J", 7.75, 3.25, 1.0),
    k("K", "K", 8.75, 3.25, 1.0), k("L", "L", 9.75, 3.25, 1.0), k("SEMICOLON", ";", 10.75, 3.25, 1.0),
    k("APOSTROPHE", "'", 11.75, 3.25, 1.0), k("ENTER", "Enter", 12.75, 3.25, 2.25),
    // ZXCV
    k("LEFTSHIFT", "Shift", 0.0, 4.25, 2.25), k("Z", "Z", 2.25, 4.25, 1.0), k("X", "X", 3.25, 4.25, 1.0), k("C", "C", 4.25, 4.25, 1.0),
    k("V", "V", 5.25, 4.25, 1.0), k("B", "B", 6.25, 4.25, 1.0), k("N", "N", 7.25, 4.25, 1.0), k("M", "M", 8.25, 4.25, 1.0),
    k("COMMA", ",", 9.25, 4.25, 1.0), k("DOT", ".", 10.25, 4.25, 1.0), k("SLASH", "/", 11.25, 4.25, 1.0),
    k("RIGHTSHIFT", "Shift", 12.25, 4.25, 2.75), k("UP", "↑", 16.25, 4.25, 1.0),
    // dolny rząd
    k("LEFTCTRL", "Ctrl", 0.0, 5.25, 1.25), k("LEFTMETA", "Win", 1.25, 5.25, 1.25), k("LEFTALT", "Alt", 2.5, 5.25, 1.25),
    k("SPACE", "", 3.75, 5.25, 6.25), k("RIGHTALT", "Alt", 10.0, 5.25, 1.25), k("FN", "Fn", 11.25, 5.25, 1.25),
    k("COMPOSE", "Menu", 12.5, 5.25, 1.25), k("RIGHTCTRL", "Ctrl", 13.75, 5.25, 1.25),
    k("LEFT", "←", 15.25, 5.25, 1.0), k("DOWN", "↓", 16.25, 5.25, 1.0), k("RIGHT", "→", 17.25, 5.25, 1.0),
];
