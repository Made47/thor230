//! Most Rust <-> QML: singleton `Thor` udostępnia stan klawiatury i operacje z thor-core.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(QString, language)]
        #[qproperty(QString, status)]
        #[qproperty(i32, effect)]
        #[qproperty(i32, brightness)]
        #[qproperty(i32, speed)]
        #[qproperty(bool, multicolor)]
        #[qproperty(QString, color)]
        /// Zwiększany po wczytaniu słownika - wymusza odświeżenie tekstów w QML.
        #[qproperty(i32, revision)]
        /// Nazwa ostatnio zastosowanego profilu.
        #[qproperty(QString, active_profile)]
        /// Zwiększany, gdy kolory klawiszy zmieniły się spoza zakładki per-key (np. profil z zasobnika).
        #[qproperty(i32, perkey_revision)]
        /// Zwiększany po każdej zmianie listy profili.
        #[qproperty(i32, profiles_revision)]
        /// Zwiększany po zmianie przemapowania lub makra.
        #[qproperty(i32, remap_revision)]
        type Thor = super::ThorRust;

        /// Ustawia język: słownik tekstów i nazw efektów (JSON z pliku qml/lang/Lang_<kod>.qml).
        #[qinvokable]
        fn set_app_language(self: Pin<&mut Thor>, code: &QString, strings: &QString, effects: &QString);
        /// Kody dostępnych języków (JSON).
        #[qinvokable]
        fn languages_json(self: &Thor) -> QString;

        /// Tłumaczenie tekstu; `lang` przekazywany z QML, żeby wiązania odświeżały się po zmianie języka.
        #[qinvokable]
        fn tr(self: &Thor, text: &QString, lang: &QString) -> QString;
        #[qinvokable]
        fn effect_name(self: &Thor, id: i32, lang: &QString) -> QString;
        #[qinvokable]
        fn version(self: &Thor) -> QString;
        #[qinvokable]
        fn effects_json(self: &Thor) -> QString;
        #[qinvokable]
        fn layout_json(self: &Thor) -> QString;
        #[qinvokable]
        fn groups_json(self: &Thor) -> QString;
        #[qinvokable]
        fn device_info_json(self: &Thor) -> QString;
        /// Kolor efektu z lokalnej kopii tabeli 0x0a („#rrggbb”).
        #[qinvokable]
        fn effect_color(self: &Thor, effect: i32) -> QString;

        /// Odczyt stanu z klawiatury. Zwraca komunikat błędu albo pusty tekst.
        #[qinvokable]
        fn read_state(self: Pin<&mut Thor>) -> QString;
        #[qinvokable]
        fn apply_effect(
            self: Pin<&mut Thor>,
            effect: i32,
            brightness: i32,
            speed: i32,
            color: &QString,
            multicolor: bool,
        ) -> QString;
        /// `json` = {"NAZWA_KLAWISZA": "rrggbb", ...}
        #[qinvokable]
        fn apply_perkey(self: Pin<&mut Thor>, json: &QString) -> QString;
        #[qinvokable]
        fn perkey_state(self: &Thor) -> QString;
        #[qinvokable]
        fn save_preset(self: &Thor, url: &QUrl, json: &QString) -> QString;
        /// Zwraca {"error": "...", "data": {...}}.
        #[qinvokable]
        fn load_preset(self: &Thor, url: &QUrl) -> QString;
        #[qinvokable]
        fn config_dir_url(self: &Thor) -> QString;
        // ---- profile
        /// [{"name", "description", "active", "effect", "color"}]; `lang` tylko do odświeżania wiązań.
        #[qinvokable]
        fn profiles_json(self: &Thor, lang: &QString) -> QString;
        /// Zapisuje bieżący stan klawiatury jako profil. Zwraca komunikat błędu albo pusty tekst.
        #[qinvokable]
        fn save_profile(self: Pin<&mut Thor>, name: &QString) -> QString;
        #[qinvokable]
        fn apply_profile(self: Pin<&mut Thor>, name: &QString) -> QString;
        #[qinvokable]
        fn rename_profile(self: Pin<&mut Thor>, old_name: &QString, new_name: &QString) -> QString;
        #[qinvokable]
        fn delete_profile(self: Pin<&mut Thor>, name: &QString) -> QString;
        #[qinvokable]
        fn profile_exists(self: &Thor, name: &QString) -> bool;
        #[qinvokable]
        fn profiles_dir_url(self: &Thor) -> QString;

        // ---- przemapowanie klawiszy i makra
        /// [{"key", "action", "default", "changed"}] dla wszystkich klawiszy.
        #[qinvokable]
        fn remap_json(self: &Thor) -> QString;
        /// {"keys": [...], "media": [...], "mouse": [...]} - listy do wyboru akcji.
        #[qinvokable]
        fn remap_options_json(self: &Thor) -> QString;
        /// Sprawdza zapis akcji (np. „ctrl+C”); zwraca komunikat błędu albo pusty tekst.
        #[qinvokable]
        fn check_action(self: &Thor, action: &QString) -> QString;
        /// Wysyła i zapisuje przemapowanie {"KLAWISZ": "akcja"}. Zwraca komunikat błędu albo pusty tekst.
        #[qinvokable]
        fn apply_remap(self: Pin<&mut Thor>, changes_json: &QString) -> QString;
        /// {"name", "sequence", "events"} makra nr 1 albo {}.
        #[qinvokable]
        fn macro_json(self: &Thor) -> QString;
        /// Zapisuje makro nr 1 (i wysyła, jeśli jest przypisane). Zwraca komunikat błędu albo pusty tekst.
        #[qinvokable]
        fn save_macro(self: Pin<&mut Thor>, name: &QString, sequence: &QString) -> QString;
        #[qinvokable]
        fn delete_macro(self: Pin<&mut Thor>) -> QString;

        // ---- ustawienia sprzętowe
        /// {"debounce": 1-5, "sleep": sekundy (0 = wyłączone), "steps": [...]} albo {"error": "..."}.
        #[qinvokable]
        fn hw_json(self: &Thor) -> QString;
        /// Zwraca komunikat błędu albo pusty tekst. sleep_seconds = 0 wyłącza uśpienie.
        #[qinvokable]
        /// double_key_ms = 0 wyłącza „Podwójny klawisz”.
        fn apply_hw(self: Pin<&mut Thor>, debounce: i32, sleep_seconds: i32, double_key_ms: i32) -> QString;
        #[qinvokable]
        fn factory_reset(self: Pin<&mut Thor>) -> QString;

        // ---- ustawienia, autostart, zasobnik
        #[qinvokable]
        fn setting_bool(self: &Thor, key: &QString, default_value: bool) -> bool;
        #[qinvokable]
        fn set_setting_bool(self: &Thor, key: &QString, value: bool);
        #[qinvokable]
        fn setting_str(self: &Thor, key: &QString) -> QString;
        #[qinvokable]
        fn set_setting_str(self: &Thor, key: &QString, value: &QString);
        #[qinvokable]
        fn autostart_enabled(self: &Thor) -> bool;
        /// Zwraca komunikat błędu albo pusty tekst.
        #[qinvokable]
        fn set_autostart(self: &Thor, on: bool) -> QString;
        /// true dokładnie wtedy, gdy klawiatura (kabel) właśnie się pojawiła od poprzedniego wywołania.
        #[qinvokable]
        fn poll_connection(self: Pin<&mut Thor>) -> bool;
        #[qinvokable]
        fn cable_connected(self: &Thor) -> bool;

        // ---- aktualizacje
        /// Czy wydanie `tag` (np. „v1.2.0”) jest nowsze od tej wersji programu.
        #[qinvokable]
        fn is_newer_version(self: &Thor, tag: &QString) -> bool;
        /// Adres API wydań; THOR230_UPDATE_URL podmienia go (tylko do testów).
        #[qinvokable]
        fn update_api_url(self: &Thor) -> QString;

        /// Ścieżka z THOR230_SCREENSHOT (tylko do testów: zrzuty zakładek i wyjście).
        #[qinvokable]
        fn screenshot_path(self: &Thor) -> QString;
    }
}

use core::pin::Pin;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use cxx_qt::CxxQtType;
use cxx_qt_lib::{QString, QUrl};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use thor_core::profiles::{self, Profile};
use thor_core::remap::{self, Action, Macro};
use thor_core::{
    config_dir, effect, effect_color, effect_state, has_params, keymap::key_index, load_colors, parse_rgb, rgb_hex, ColorChoice,
    Config, Device, Error, CUSTOM_EFFECT, EFFECTS, GROUPS, LAYOUT, VERSION,
};

pub struct ThorRust {
    language: QString,
    status: QString,
    effect: i32,
    brightness: i32,
    speed: i32,
    multicolor: bool,
    color: QString,
    revision: i32,
    active_profile: QString,
    perkey_revision: i32,
    profiles_revision: i32,
    remap_revision: i32,
    last: Option<Config>,
    /// stan kabla przy ostatnim poll_connection
    connected: bool,
    /// tekst polski -> tłumaczenie (aktywny język)
    strings: HashMap<String, String>,
    /// numer efektu -> nazwa (aktywny język)
    effect_names: HashMap<u8, String>,
}

impl Default for ThorRust {
    fn default() -> Self {
        Self {
            language: QString::from(crate::settings::language().as_str()),
            status: QString::default(),
            effect: 1,
            brightness: 4,
            speed: 4,
            multicolor: false,
            color: QString::from("#00b7ff"),
            revision: 0,
            active_profile: QString::from(profiles::active().unwrap_or_default().as_str()),
            perkey_revision: 0,
            profiles_revision: 0,
            remap_revision: 0,
            last: None,
            connected: false,
            strings: HashMap::new(),
            effect_names: HashMap::new(),
        }
    }
}

impl ThorRust {
    fn t(&self, key: &str) -> String {
        self.strings.get(key).cloned().unwrap_or_else(|| key.to_string())
    }

    fn effect_label(&self, id: u8) -> String {
        if let Some(n) = self.effect_names.get(&id) {
            return n.clone();
        }
        effect(id).map(|e| e.name_pl.to_string()).unwrap_or_else(|| format!("{} {id}", self.t("Efekt")))
    }

    /// Komunikat błędu w aktywnym języku.
    fn error_text(&self, e: &Error) -> String {
        match e {
            Error::NotFound => self.t(
                "Nie znaleziono klawiatury Thor 230 - ani na kablu USB (331a:5023), ani przez odbiornik 2.4 GHz (3554:fa09).\n\
                 Podłącz kabel albo odbiornik; przy odbiorniku obudź klawiaturę dowolnym klawiszem.",
            ),
            Error::NoAccess(p) => format!(
                "{}\n{}",
                self.t("Brak dostępu do {path}.\n\nDodaj regułę udev (raz):").replace("{path}", &p.display().to_string()),
                thor_core::UDEV_HINT
            ),
            Error::Io(err) => format!("{} {err}", self.t("Błąd komunikacji z klawiaturą:")),
            other => other.to_string(),
        }
    }

    /// Opis stanu w aktywnym języku.
    fn describe(&self, block: &Config) -> String {
        let st = effect_state(block);
        let mut txt = self.effect_label(st.effect);
        if has_params(st.effect) {
            let info = effect(st.effect);
            let mut parts = vec![format!("{} {}", self.t("natężenie"), st.brightness)];
            if info.is_none_or(|i| i.speed) {
                parts.push(format!("{} {}", self.t("prędkość"), st.speed));
            }
            if info.is_none_or(|i| i.color) {
                parts.push(self.t(if st.multicolor { "wielokolorowy" } else { "jeden kolor" }));
            }
            txt += &format!(" – {}", parts.join(", "));
        }
        txt
    }

    /// Opis profilu w aktywnym języku.
    fn profile_text(&self, p: &Profile) -> String {
        let mut txt = self.effect_label(p.effect);
        if p.effect == CUSTOM_EFFECT {
            txt += &format!(" – {}", self.t("klawiszy: {n}").replace("{n}", &p.keys.len().to_string()));
        } else if has_params(p.effect) {
            let info = effect(p.effect);
            let mut parts = vec![format!("{} {}", self.t("natężenie"), p.brightness)];
            if info.is_none_or(|i| i.speed) {
                parts.push(format!("{} {}", self.t("prędkość"), p.speed));
            }
            if info.is_none_or(|i| i.color) {
                parts.push(if p.multicolor {
                    self.t("wielokolorowy")
                } else if p.color.is_empty() {
                    self.t("jeden kolor")
                } else {
                    format!("#{}", p.color)
                });
            }
            txt += &format!(" – {}", parts.join(", "));
        }
        txt
    }
}

/// „v1.2.3” / „1.2” -> [1, 2, 3]
fn version_parts(v: &str) -> Vec<u64> {
    v.trim()
        .trim_start_matches(['v', 'V'])
        .split(['-', '+'])
        .next()
        .unwrap_or("")
        .split('.')
        .map(|x| x.parse::<u64>().unwrap_or(0))
        .collect()
}

fn newer(candidate: &str, current: &str) -> bool {
    let (mut a, mut b) = (version_parts(candidate), version_parts(current));
    let n = a.len().max(b.len());
    a.resize(n, 0);
    b.resize(n, 0);
    a > b
}

/// Otwiera klawiaturę. Zmienna THOR230_MOCK_GET (hex odpowiedzi GET_REPORT) służy wyłącznie do testów bez sprzętu.
fn open_device() -> Result<Device, Error> {
    if let Ok(hex) = std::env::var("THOR230_MOCK_GET") {
        let mut v: Vec<u8> = (0..hex.len() / 2).filter_map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok()).collect();
        v.resize(thor_core::FRAME_LEN, 0);
        return Ok(Device::mocked(v));
    }
    Device::open(false)
}

fn url_path(url: &QUrl) -> PathBuf {
    // QUrl::toLocalFile - poprawnie także dla ścieżek Windows (file:///C:/...)
    url.to_local_file().map(|q| PathBuf::from(q.to_string())).unwrap_or_else(|| PathBuf::from(url.to_string()))
}

impl qobject::Thor {
    fn fill_from(mut self: Pin<&mut Self>, block: Config) {
        let st = effect_state(&block);
        self.as_mut().set_effect(st.effect as i32);
        self.as_mut().set_brightness(st.brightness as i32);
        self.as_mut().set_speed(st.speed as i32);
        self.as_mut().set_multicolor(st.multicolor);
        if effect(st.effect).is_some_and(|e| e.color) {
            let c = effect_color(&load_colors(), st.effect);
            if c != [0, 0, 0] {
                self.as_mut().set_color(QString::from(format!("#{}", rgb_hex(c)).as_str()));
            }
        }
        let text = format!("{}{}", self.rust().t("Stan: "), self.rust().describe(&block));
        self.as_mut().set_status(QString::from(text.as_str()));
        self.as_mut().rust_mut().last = Some(block);
    }

    pub fn set_app_language(mut self: Pin<&mut Self>, code: &QString, strings: &QString, effects: &QString) {
        let strings: HashMap<String, String> = serde_json::from_str(&strings.to_string()).unwrap_or_default();
        let effects_raw: HashMap<String, String> = serde_json::from_str(&effects.to_string()).unwrap_or_default();
        let effect_names = effects_raw.into_iter().filter_map(|(k, v)| Some((k.parse::<u8>().ok()?, v))).collect();
        {
            let mut r = self.as_mut().rust_mut();
            r.strings = strings;
            r.effect_names = effect_names;
        }
        crate::settings::set_language(&code.to_string());
        // language + revision odświeżają wszystkie wiązania t(...) w QML (także przy tym samym kodzie)
        self.as_mut().set_language(code.clone());
        let rev = *self.revision() + 1;
        self.as_mut().set_revision(rev);
        if let Some(b) = self.rust().last {
            self.as_mut().fill_from(b);
        }
    }

    pub fn languages_json(&self) -> QString {
        QString::from(json!(crate::settings::available()).to_string().as_str())
    }

    pub fn tr(&self, text: &QString, _lang: &QString) -> QString {
        QString::from(self.rust().t(&text.to_string()).as_str())
    }

    pub fn effect_name(&self, id: i32, _lang: &QString) -> QString {
        QString::from(self.rust().effect_label(id.clamp(0, 255) as u8).as_str())
    }

    pub fn version(&self) -> QString {
        QString::from(VERSION)
    }

    pub fn effects_json(&self) -> QString {
        let v: Vec<Value> = EFFECTS
            .iter()
            .map(|e| json!({"id": e.id, "pl": e.name_pl, "en": e.name_en, "speed": e.speed, "color": e.color, "params": e.params}))
            .collect();
        QString::from(Value::Array(v).to_string().as_str())
    }

    pub fn layout_json(&self) -> QString {
        let v: Vec<Value> = LAYOUT
            .iter()
            .map(|k| json!({"name": k.name, "label": k.label, "x": k.x, "y": k.y, "w": k.w}))
            .collect();
        QString::from(Value::Array(v).to_string().as_str())
    }

    pub fn groups_json(&self) -> QString {
        let mut m = Map::new();
        for (name, _) in GROUPS {
            m.insert(name.to_string(), json!(thor_core::keymap::group_keys(name).unwrap_or_default()));
        }
        QString::from(Value::Object(m).to_string().as_str())
    }

    pub fn device_info_json(&self) -> QString {
        let v: Vec<Value> = thor_core::device_info()
            .iter()
            .map(|d| {
                json!({
                    "cable": d.is_cable, "model": d.model, "vendor": d.vendor,
                    "vidpid": format!("{:04x}:{:04x}", d.vid, d.pid), "firmware": d.firmware,
                    "speed": d.speed_mbps, "bus": d.bus, "devnum": d.devnum
                })
            })
            .collect();
        QString::from(Value::Array(v).to_string().as_str())
    }

    pub fn effect_color(&self, effect: i32) -> QString {
        let c = effect_color(&load_colors(), effect.clamp(0, 34) as u8);
        if c == [0, 0, 0] {
            QString::default()
        } else {
            QString::from(format!("#{}", rgb_hex(c)).as_str())
        }
    }

    pub fn read_state(mut self: Pin<&mut Self>) -> QString {
                match open_device().and_then(|d| d.read_cfg()) {
            Ok(b) => {
                self.as_mut().fill_from(b);
                QString::default()
            }
            Err(e) => QString::from(self.rust().error_text(&e).as_str()),
        }
    }

    pub fn apply_effect(
        mut self: Pin<&mut Self>,
        effect_id: i32,
        brightness: i32,
        speed: i32,
        color: &QString,
        multicolor: bool,
    ) -> QString {
                let eff = effect_id.clamp(0, 255) as u8;
        let info = effect(eff);
        let params = has_params(eff);
        let (b, s, choice) = if params {
            let b = Some(brightness.clamp(0, 4) as u8);
            let s = if info.is_none_or(|i| i.speed) { Some(speed.clamp(0, 4) as u8) } else { None };
            let choice = if info.is_none_or(|i| i.color) {
                if multicolor {
                    ColorChoice::Multicolor
                } else {
                    match parse_rgb(&color.to_string()) {
                        Ok(c) => ColorChoice::Single(c),
                        Err(e) => return QString::from(self.rust().error_text(&e).as_str()),
                    }
                }
            } else {
                ColorChoice::Keep
            };
            (b, s, choice)
        } else {
            (None, None, ColorChoice::Keep)
        };
        let result = open_device().and_then(|dev| thor_core::apply_effect(&dev, eff, b, s, choice));
        match result {
            Ok(a) => {
                self.as_mut().fill_from(a.after);
                self.as_mut().mark_manual();
                QString::default()
            }
            Err(e) => QString::from(self.rust().error_text(&e).as_str()),
        }
    }

    pub fn apply_perkey(mut self: Pin<&mut Self>, json_text: &QString) -> QString {
                let parsed: Map<String, Value> = match serde_json::from_str(&json_text.to_string()) {
            Ok(Value::Object(m)) => m,
            _ => return QString::from(self.rust().t("Nieprawidłowe kolory klawiszy").as_str()),
        };
        let mut keys = vec![];
        for (name, v) in &parsed {
            let (Some(idx), Some(hex)) = (key_index(name), v.as_str()) else { continue };
            match parse_rgb(hex) {
                Ok(c) => keys.push((idx, c)),
                Err(e) => return QString::from(self.rust().error_text(&e).as_str()),
            }
        }
        match open_device().and_then(|dev| thor_core::apply_perkey(&dev, &keys)) {
            Ok(a) => {
                let named = parsed
                    .iter()
                    .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.trim_start_matches('#').to_lowercase())))
                    .collect();
                profiles::save_perkey_state(&named);
                self.as_mut().fill_from(a.after);
                self.as_mut().mark_manual();
                QString::default()
            }
            Err(e) => QString::from(self.rust().error_text(&e).as_str()),
        }
    }

    pub fn perkey_state(&self) -> QString {
        QString::from(json!(profiles::load_perkey_state()).to_string().as_str())
    }

    pub fn save_preset(&self, url: &QUrl, json_text: &QString) -> QString {
        let mut p = url_path(url);
        if p.extension().is_none() {
            p.set_extension("json");
        }
        let pretty = serde_json::from_str::<Value>(&json_text.to_string())
            .map(|v| serde_json::to_string_pretty(&v).unwrap_or_default())
            .unwrap_or_else(|_| json_text.to_string());
        match fs::write(&p, pretty) {
            Ok(()) => QString::default(),
            Err(e) => QString::from(format!("{}: {e}", p.display()).as_str()),
        }
    }

    pub fn load_preset(&self, url: &QUrl) -> QString {
        let p = url_path(url);
        let out = match fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|s| {
            serde_json::from_str::<Value>(&s).map_err(|e| e.to_string())
        }) {
            Ok(v @ Value::Object(_)) => json!({"error": "", "data": v}),
            Ok(_) => json!({"error": format!("{}: oczekiwano obiektu JSON", p.display()), "data": {}}),
            Err(e) => json!({"error": format!("{}: {e}", p.display()), "data": {}}),
        };
        QString::from(out.to_string().as_str())
    }

    pub fn screenshot_path(&self) -> QString {
        QString::from(std::env::var("THOR230_SCREENSHOT").unwrap_or_default().as_str())
    }

    pub fn config_dir_url(&self) -> QString {
        let d = config_dir();
        let _ = fs::create_dir_all(&d);
        QUrl::from_local_file(&QString::from(d.display().to_string().as_str())).to_qstring()
    }

    /// Ręczna zmiana z panelu: ustawienia nie pochodzą już z żadnego profilu.
    fn mark_manual(mut self: Pin<&mut Self>) {
        if !self.active_profile().is_empty() {
            self.as_mut().set_active_profile(QString::default());
        }
    }

    fn bump_profiles(mut self: Pin<&mut Self>) {
        let r = *self.profiles_revision() + 1;
        self.as_mut().set_profiles_revision(r);
    }

    pub fn profiles_json(&self, _lang: &QString) -> QString {
        let active = self.active_profile().to_string();
        let v: Vec<Value> = profiles::list()
            .iter()
            .map(|p| {
                json!({
                    "name": p.name,
                    "description": self.rust().profile_text(p),
                    "active": p.name.eq_ignore_ascii_case(&active),
                    "effect": p.effect,
                    "color": if p.color.is_empty() { String::new() } else { format!("#{}", p.color) },
                })
            })
            .collect();
        QString::from(Value::Array(v).to_string().as_str())
    }

    pub fn save_profile(mut self: Pin<&mut Self>, name: &QString) -> QString {
        let name = name.to_string();
        if name.trim().is_empty() {
            return QString::from(self.rust().t("Podaj nazwę profilu.").as_str());
        }
        // stan z klawiatury; bez klawiatury - ostatnio odczytany
        let block = match open_device().and_then(|d| d.read_cfg()) {
            Ok(b) => b,
            Err(e) => match self.rust().last {
                Some(b) => b,
                None => return QString::from(self.rust().error_text(&e).as_str()),
            },
        };
        let p = Profile::from_state(&name, &block);
        match profiles::save(&p) {
            Ok(_) => {
                profiles::set_active(&p.name);
                self.as_mut().set_active_profile(QString::from(p.name.as_str()));
                self.as_mut().bump_profiles();
                QString::default()
            }
            Err(e) => QString::from(self.rust().error_text(&e).as_str()),
        }
    }

    pub fn apply_profile(mut self: Pin<&mut Self>, name: &QString) -> QString {
        let result = profiles::load(&name.to_string()).and_then(|p| {
            let dev = open_device()?;
            profiles::apply(&dev, &p).map(|a| (p, a))
        });
        match result {
            Ok((p, a)) => {
                self.as_mut().fill_from(a.after);
                self.as_mut().set_active_profile(QString::from(p.name.as_str()));
                if p.effect == CUSTOM_EFFECT {
                    let r = *self.perkey_revision() + 1;
                    self.as_mut().set_perkey_revision(r);
                }
                self.as_mut().bump_profiles();
                QString::default()
            }
            Err(e) => QString::from(self.rust().error_text(&e).as_str()),
        }
    }

    pub fn rename_profile(mut self: Pin<&mut Self>, old_name: &QString, new_name: &QString) -> QString {
        let (old, new) = (old_name.to_string(), new_name.to_string());
        if !profiles::load(&new).is_ok_and(|p| p.name.eq_ignore_ascii_case(&old)) && profiles::load(&new).is_ok() {
            return QString::from(self.rust().t("Profil o tej nazwie już istnieje.").as_str());
        }
        match profiles::rename(&old, &new) {
            Ok(()) => {
                if self.active_profile().to_string().eq_ignore_ascii_case(&old) {
                    self.as_mut().set_active_profile(QString::from(new.trim()));
                }
                self.as_mut().bump_profiles();
                QString::default()
            }
            Err(e) => QString::from(self.rust().error_text(&e).as_str()),
        }
    }

    pub fn delete_profile(mut self: Pin<&mut Self>, name: &QString) -> QString {
        let name = name.to_string();
        match profiles::delete(&name) {
            Ok(()) => {
                if self.active_profile().to_string().eq_ignore_ascii_case(&name) {
                    self.as_mut().set_active_profile(QString::default());
                }
                self.as_mut().bump_profiles();
                QString::default()
            }
            Err(e) => QString::from(self.rust().error_text(&e).as_str()),
        }
    }

    pub fn profile_exists(&self, name: &QString) -> bool {
        profiles::load(&name.to_string()).is_ok()
    }

    pub fn profiles_dir_url(&self) -> QString {
        let d = profiles::profiles_dir();
        let _ = fs::create_dir_all(&d);
        QUrl::from_local_file(&QString::from(d.display().to_string().as_str())).to_qstring()
    }

    pub fn setting_bool(&self, key: &QString, default_value: bool) -> bool {
        crate::settings::get_bool(&key.to_string(), default_value)
    }

    pub fn set_setting_bool(&self, key: &QString, value: bool) {
        crate::settings::set_bool(&key.to_string(), value);
    }

    pub fn setting_str(&self, key: &QString) -> QString {
        QString::from(crate::settings::get_str(&key.to_string()).as_str())
    }

    pub fn set_setting_str(&self, key: &QString, value: &QString) {
        crate::settings::set_str(&key.to_string(), &value.to_string());
    }

    pub fn autostart_enabled(&self) -> bool {
        crate::autostart::enabled()
    }

    pub fn set_autostart(&self, on: bool) -> QString {
        match crate::autostart::set(on) {
            Ok(()) => QString::default(),
            Err(e) => QString::from(format!("{} {e}", self.rust().t("Nie udało się zmienić autostartu:")).as_str()),
        }
    }

    pub fn poll_connection(mut self: Pin<&mut Self>) -> bool {
        let now = std::env::var_os("THOR230_MOCK_GET").is_some() || thor_core::cable_connected();
        let was = self.rust().connected;
        self.as_mut().rust_mut().connected = now;
        now && !was
    }

    pub fn cable_connected(&self) -> bool {
        std::env::var_os("THOR230_MOCK_GET").is_some() || thor_core::cable_connected()
    }

    pub fn is_newer_version(&self, tag: &QString) -> bool {
        newer(&tag.to_string(), VERSION)
    }

    pub fn update_api_url(&self) -> QString {
        let url = std::env::var("THOR230_UPDATE_URL")
            .unwrap_or_else(|_| "https://api.github.com/repos/Made47/thor230/releases/latest".into());
        QString::from(url.as_str())
    }

    fn bump_remap(mut self: Pin<&mut Self>) {
        let r = *self.remap_revision() + 1;
        self.as_mut().set_remap_revision(r);
    }

    pub fn remap_json(&self) -> QString {
        let changes = remap::load_changes();
        let mut km: Vec<_> = thor_core::KEYMAP.to_vec();
        km.sort_by_key(|&(_, i)| i);
        let v: Vec<Value> = km
            .iter()
            .map(|&(n, i)| {
                let a = changes.get(n).copied();
                json!({
                    "key": n,
                    "action": a.unwrap_or(Action::Default).to_string(),
                    "default": remap::default_action(i).to_string(),
                    "changed": a.is_some(),
                })
            })
            .collect();
        QString::from(Value::Array(v).to_string().as_str())
    }

    pub fn remap_options_json(&self) -> QString {
        let mut keys: Vec<&str> = thor_core::KEYMAP.iter().map(|&(n, _)| n).filter(|n| remap::usage_of(n).is_some()).collect();
        keys.sort_by_key(|n| thor_core::keymap::key_index(n));
        let v = json!({
            "keys": keys,
            "media": remap::MEDIA.iter().map(|m| m.0.to_lowercase()).collect::<Vec<_>>(),
            "mouse": remap::MOUSE.iter().map(|m| m.0.to_lowercase()).collect::<Vec<_>>(),
        });
        QString::from(v.to_string().as_str())
    }

    pub fn check_action(&self, action: &QString) -> QString {
        match action.to_string().parse::<Action>() {
            Ok(_) => QString::default(),
            Err(e) => QString::from(self.rust().error_text(&e).as_str()),
        }
    }

    pub fn apply_remap(mut self: Pin<&mut Self>, changes_json: &QString) -> QString {
        let raw: BTreeMap<String, String> = match serde_json::from_str(&changes_json.to_string()) {
            Ok(m) => m,
            Err(e) => return QString::from(e.to_string().as_str()),
        };
        let mut changes = BTreeMap::new();
        for (k, v) in raw {
            let a: Action = match v.parse() {
                Ok(a) => a,
                Err(e) => return QString::from(format!("{k}: {}", self.rust().error_text(&e)).as_str()),
            };
            let Some(i) = thor_core::keymap::key_index(&k) else { continue };
            if a != Action::Default && a != remap::default_action(i) {
                changes.insert(k.to_uppercase(), a);
            }
        }
        let macros = remap::load_macros();
        let result = open_device().and_then(|dev| remap::apply(&dev, &changes, &macros)).and_then(|_| remap::save_changes(&changes));
        match result {
            Ok(()) => {
                self.as_mut().bump_remap();
                QString::default()
            }
            Err(e) => QString::from(self.rust().error_text(&e).as_str()),
        }
    }

    pub fn macro_json(&self) -> QString {
        let v = match remap::load_macros().get(&1) {
            Some(m) => json!({ "name": m.name, "sequence": m.sequence(), "events": m.events.len() }),
            None => json!({}),
        };
        QString::from(v.to_string().as_str())
    }

    pub fn save_macro(mut self: Pin<&mut Self>, name: &QString, sequence: &QString) -> QString {
        let m = match Macro::from_sequence(&name.to_string(), &sequence.to_string(), 20) {
            Ok(m) => m,
            Err(e) => return QString::from(self.rust().error_text(&e).as_str()),
        };
        let mut macros = remap::load_macros();
        macros.insert(1, m);
        let changes = remap::load_changes();
        let assigned = changes.values().any(|a| matches!(a, Action::Macro { id: 1, .. }));
        let sent = if assigned { open_device().and_then(|dev| remap::apply(&dev, &changes, &macros)) } else { Ok(()) };
        match sent.and_then(|_| remap::save_macros(&macros)) {
            Ok(()) => {
                self.as_mut().bump_remap();
                QString::default()
            }
            Err(e) => QString::from(self.rust().error_text(&e).as_str()),
        }
    }

    pub fn delete_macro(mut self: Pin<&mut Self>) -> QString {
        let mut macros = remap::load_macros();
        macros.remove(&1);
        let mut changes = remap::load_changes();
        let before = changes.len();
        changes.retain(|_, a| !matches!(a, Action::Macro { id: 1, .. }));
        let sent = if changes.len() != before {
            open_device().and_then(|dev| remap::apply(&dev, &changes, &macros))
        } else {
            Ok(())
        };
        match sent.and_then(|_| remap::save_macros(&macros)).and_then(|_| remap::save_changes(&changes)) {
            Ok(()) => {
                self.as_mut().bump_remap();
                QString::default()
            }
            Err(e) => QString::from(self.rust().error_text(&e).as_str()),
        }
    }

    pub fn hw_json(&self) -> QString {
        let v = match open_device().and_then(|d| d.read_cfg()) {
            Ok(b) => json!({
                "debounce": thor_core::hw::debounce(&b),
                "sleep": thor_core::hw::sleep(&b).unwrap_or(0),
                "double_key": thor_core::hw::double_key(&b).unwrap_or(0),
                "steps": thor_core::hw::SLEEP_STEPS,
            }),
            Err(e) => json!({ "error": self.rust().error_text(&e), "steps": thor_core::hw::SLEEP_STEPS }),
        };
        QString::from(v.to_string().as_str())
    }

    pub fn apply_hw(mut self: Pin<&mut Self>, debounce: i32, sleep_seconds: i32, double_key_ms: i32) -> QString {
        let change = thor_core::hw::HwChange {
            debounce: Some(debounce.clamp(1, 5) as u8),
            sleep: Some((sleep_seconds > 0).then_some(sleep_seconds as u32)),
            double_key: Some((double_key_ms > 0).then_some(double_key_ms.clamp(10, 127) as u8)),
        };
        match open_device().and_then(|dev| thor_core::hw::apply(&dev, change)) {
            Ok(a) => {
                self.as_mut().fill_from(a.after);
                QString::default()
            }
            Err(e) => QString::from(self.rust().error_text(&e).as_str()),
        }
    }

    pub fn factory_reset(mut self: Pin<&mut Self>) -> QString {
        match open_device().and_then(|dev| thor_core::hw::factory_reset(&dev)) {
            Ok(a) => {
                self.as_mut().fill_from(a.after);
                self.as_mut().mark_manual();
                self.as_mut().bump_remap();
                QString::default()
            }
            Err(e) => QString::from(self.rust().error_text(&e).as_str()),
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn wersje() {
        assert!(super::newer("v1.1.0", "1.0.0"));
        assert!(super::newer("1.0.10", "1.0.9"));
        assert!(super::newer("v2", "1.9.9"));
        assert!(!super::newer("v1.0.0", "1.0.0"));
        assert!(!super::newer("v1.0", "1.0.0"));
        assert!(!super::newer("v0.9.9", "1.0.0"));
        assert!(!super::newer("v1.0.0-rc1", "1.0.0"));
    }
}
