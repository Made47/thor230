//! Profile: nazwane zestawy ustawień (efekt + parametry + kolory klawiszy) w `<config>/profiles/*.json`.
//!
//! ```json
//! { "name": "Gry", "effect": 21, "brightness": 4, "speed": 2,
//!   "color": "ff0000", "multicolor": false, "keys": { "W": "ff0000", "A": "ff0000" } }
//! ```
//! `keys` ma znaczenie tylko dla efektu 21 (Własny). Pliki można edytować ręcznie.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::keymap::key_index;
use crate::{
    apply_effect, apply_perkey, config_dir, effect, effect_color, effect_state, has_params, load_colors, parse_rgb,
    rgb_hex, Applied, ColorChoice, Config, Device, Error, Result, CUSTOM_EFFECT,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub effect: u8,
    #[serde(default = "four")]
    pub brightness: u8,
    #[serde(default = "four")]
    pub speed: u8,
    /// „rrggbb”; pusty = kolor bez zmian.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub color: String,
    #[serde(default)]
    pub multicolor: bool,
    /// nazwa klawisza -> „rrggbb” (tylko efekt Własny)
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub keys: BTreeMap<String, String>,
}

fn four() -> u8 {
    4
}

impl Profile {
    /// Profil z bloku konfiguracji odczytanego z klawiatury, lokalnej kopii kolorów i ostatnich kolorów klawiszy.
    pub fn from_state(name: &str, block: &Config) -> Profile {
        let st = effect_state(block);
        let mut p = Profile {
            name: name.trim().to_string(),
            effect: st.effect,
            brightness: st.brightness,
            speed: st.speed,
            color: String::new(),
            multicolor: st.multicolor,
            keys: BTreeMap::new(),
        };
        if effect(st.effect).is_some_and(|e| e.color) {
            let c = effect_color(&load_colors(), st.effect);
            if c != [0, 0, 0] {
                p.color = rgb_hex(c);
            }
        }
        if st.effect == CUSTOM_EFFECT || st.custom {
            p.effect = CUSTOM_EFFECT;
            p.keys = load_perkey_state();
        }
        p
    }

    /// Sprawdza poprawność (numer efektu, zakresy, kolory, nazwy klawiszy).
    pub fn validate(&self) -> Result<()> {
        if self.name.trim().is_empty() {
            return Err(Error::Invalid("profil bez nazwy".into()));
        }
        if effect(self.effect).is_none() {
            return Err(Error::Invalid(format!("profil „{}”: nieznany efekt {}", self.name, self.effect)));
        }
        if self.brightness > 4 || self.speed > 4 {
            return Err(Error::Invalid(format!("profil „{}”: natężenie i prędkość 0-4", self.name)));
        }
        if !self.color.is_empty() {
            parse_rgb(&self.color)?;
        }
        for (k, v) in &self.keys {
            if key_index(k).is_none() {
                return Err(Error::Invalid(format!("profil „{}”: nieznany klawisz {k}", self.name)));
            }
            parse_rgb(v)?;
        }
        Ok(())
    }
}

/// Katalog profili.
pub fn profiles_dir() -> PathBuf {
    config_dir().join("profiles")
}

/// Nazwa pliku z nazwy profilu: litery i cyfry (także spoza ASCII) bez zmian, reszta jako „_”.
pub fn file_stem(name: &str) -> String {
    let s: String = name.trim().chars().map(|c| if c.is_alphanumeric() || c == '-' { c } else { '_' }).collect();
    if s.is_empty() {
        "_".into()
    } else {
        s.to_lowercase()
    }
}

fn path_for(name: &str) -> PathBuf {
    profiles_dir().join(format!("{}.json", file_stem(name)))
}

/// Wszystkie profile, posortowane po nazwie (pliki z błędami są pomijane).
pub fn list() -> Vec<Profile> {
    let mut out: Vec<Profile> = fs::read_dir(profiles_dir())
        .map(|r| r.flatten().map(|e| e.path()).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .filter_map(|p| serde_json::from_str::<Profile>(&fs::read_to_string(p).ok()?).ok())
        .filter(|p| p.validate().is_ok())
        .collect();
    out.sort_by_key(|p| p.name.to_lowercase());
    out
}

/// Profil po nazwie (bez względu na wielkość liter).
pub fn load(name: &str) -> Result<Profile> {
    let want = name.trim().to_lowercase();
    list()
        .into_iter()
        .find(|p| p.name.to_lowercase() == want)
        .ok_or_else(|| Error::Invalid(format!("Nie ma profilu „{name}”.")))
}

pub fn save(p: &Profile) -> Result<PathBuf> {
    p.validate()?;
    fs::create_dir_all(profiles_dir())?;
    // ta sama nazwa (inna wielkość liter) zastępuje stary plik
    if let Ok(old) = load(&p.name) {
        let _ = fs::remove_file(path_for(&old.name));
    }
    let path = path_for(&p.name);
    fs::write(&path, serde_json::to_string_pretty(p).unwrap_or_default())?;
    Ok(path)
}

pub fn delete(name: &str) -> Result<()> {
    let p = load(name)?;
    fs::remove_file(path_for(&p.name))?;
    if active().is_some_and(|a| a.eq_ignore_ascii_case(&p.name)) {
        let _ = fs::remove_file(active_file());
    }
    Ok(())
}

pub fn rename(old: &str, new: &str) -> Result<()> {
    let mut p = load(old)?;
    let new = new.trim();
    if new.is_empty() {
        return Err(Error::Invalid("pusta nazwa".into()));
    }
    if !p.name.eq_ignore_ascii_case(new) && load(new).is_ok() {
        return Err(Error::Invalid(format!("Profil „{new}” już istnieje.")));
    }
    let was_active = active().is_some_and(|a| a.eq_ignore_ascii_case(&p.name));
    fs::remove_file(path_for(&p.name))?;
    p.name = new.to_string();
    save(&p)?;
    if was_active {
        set_active(new);
    }
    Ok(())
}

fn active_file() -> PathBuf {
    profiles_dir().join("active")
}

/// Nazwa ostatnio zastosowanego profilu.
pub fn active() -> Option<String> {
    let s = fs::read_to_string(active_file()).ok()?;
    let s = s.trim();
    (!s.is_empty()).then(|| s.to_string())
}

pub fn set_active(name: &str) {
    let _ = fs::create_dir_all(profiles_dir());
    let _ = fs::write(active_file(), name.trim());
}

/// Wysyła profil do klawiatury (ta sama sekwencja co przy ręcznej zmianie) i zapamiętuje go jako aktywny.
pub fn apply(dev: &Device, p: &Profile) -> Result<Applied> {
    p.validate()?;
    let applied = if p.effect == CUSTOM_EFFECT {
        let mut keys = vec![];
        for (k, v) in &p.keys {
            if let Some(i) = key_index(k) {
                keys.push((i, parse_rgb(v)?));
            }
        }
        let a = apply_perkey(dev, &keys)?;
        if !dev.dry_run {
            save_perkey_state(&p.keys);
        }
        a
    } else if has_params(p.effect) {
        let info = effect(p.effect);
        let speed = info.is_none_or(|i| i.speed).then_some(p.speed);
        let choice = if !info.is_none_or(|i| i.color) {
            ColorChoice::Keep
        } else if p.multicolor {
            ColorChoice::Multicolor
        } else if p.color.is_empty() {
            ColorChoice::Keep
        } else {
            ColorChoice::Single(parse_rgb(&p.color)?)
        };
        apply_effect(dev, p.effect, Some(p.brightness), speed, choice)?
    } else {
        apply_effect(dev, p.effect, None, None, ColorChoice::Keep)?
    };
    if !dev.dry_run {
        set_active(&p.name);
    }
    Ok(applied)
}

// ---------------------------------------------------------------- ostatnie kolory klawiszy

fn perkey_state_file() -> PathBuf {
    config_dir().join("perkey.json")
}

/// Ostatnio wysłane kolory klawiszy (nazwa -> „rrggbb”) – klawiatura nie pozwala ich odczytać.
pub fn load_perkey_state() -> BTreeMap<String, String> {
    let m: BTreeMap<String, String> = fs::read_to_string(perkey_state_file())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    m.into_iter()
        .filter(|(k, v)| key_index(k).is_some() && parse_rgb(v).is_ok())
        .map(|(k, v)| (k, v.trim_start_matches('#').to_lowercase()))
        .collect()
}

pub fn save_perkey_state(keys: &BTreeMap<String, String>) {
    let _ = fs::create_dir_all(config_dir());
    let _ = fs::write(perkey_state_file(), serde_json::to_string(keys).unwrap_or_default());
}
