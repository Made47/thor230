//! Ustawienia GUI w <katalog ustawień>/gui.json (wspólne z wersją w Pythonie).
//!
//! Klucze: language, tray, close_to_tray, restore_on_connect, connect_profile,
//! check_updates, last_update_check, skipped_version, tray_hint_shown.

use std::fs;

use serde_json::{Map, Value};
use thor_core::config_dir;

fn path() -> std::path::PathBuf {
    config_dir().join("gui.json")
}

fn load() -> Map<String, Value> {
    fs::read_to_string(path())
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

fn store(key: &str, v: Value) {
    let mut m = load();
    m.insert(key.into(), v);
    let _ = fs::create_dir_all(config_dir());
    let _ = fs::write(path(), serde_json::to_string_pretty(&Value::Object(m)).unwrap_or_default());
}

pub fn get_bool(key: &str, default: bool) -> bool {
    load().get(key).and_then(Value::as_bool).unwrap_or(default)
}

pub fn set_bool(key: &str, v: bool) {
    store(key, Value::Bool(v));
}

pub fn get_str(key: &str) -> String {
    match load().get(key) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

pub fn set_str(key: &str, v: &str) {
    store(key, Value::String(v.into()));
}

/// Kody języków wykryte przy kompilacji (pliki qml/lang/Lang_<kod>.qml).
pub fn available() -> Vec<&'static str> {
    env!("THOR_LANGS").split(',').filter(|s| !s.is_empty()).collect()
}

/// Język systemu, jeśli jest dostępny; w przeciwnym razie angielski.
fn default_language() -> String {
    let sys = sys_locale::get_locale().unwrap_or_default().to_lowercase();
    let code: String = sys.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    if available().contains(&code.as_str()) {
        code
    } else {
        "en".into()
    }
}

pub fn language() -> String {
    match load().get("language").and_then(Value::as_str) {
        Some(l) if available().contains(&l) => l.to_string(),
        _ => default_language(),
    }
}

pub fn set_language(code: &str) {
    set_str("language", code);
}
