//! Ustawienia GUI w ~/.config/thorctl/gui.json (wspólne z wersją w Pythonie).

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
    let mut m = load();
    m.insert("language".into(), Value::String(code.into()));
    let _ = fs::create_dir_all(config_dir());
    let _ = fs::write(path(), serde_json::to_string_pretty(&Value::Object(m)).unwrap_or_default());
}
