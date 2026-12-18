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
use thor_core::{
    config_dir, effect, effect_color, effect_state, has_params, keymap::key_index, load_colors, parse_rgb, rgb_hex, ColorChoice,
    Config, Device, Error, EFFECTS, GROUPS, KEYMAP, LAYOUT, VERSION,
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
    last: Option<Config>,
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
            last: None,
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
                "Nie znaleziono klawiatury 331a:5023 na kablu USB (interfejs 1).\n\
                 Podłącz klawiaturę kablem - przez odbiornik 2.4 GHz sterowanie podświetleniem nie działa.",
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

fn perkey_state_file() -> PathBuf {
    config_dir().join("perkey.json")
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
                let _ = fs::create_dir_all(config_dir());
                let _ = fs::write(perkey_state_file(), Value::Object(parsed).to_string());
                self.as_mut().fill_from(a.after);
                QString::default()
            }
            Err(e) => QString::from(self.rust().error_text(&e).as_str()),
        }
    }

    pub fn perkey_state(&self) -> QString {
        let s = fs::read_to_string(perkey_state_file()).unwrap_or_else(|_| "{}".into());
        // tylko znane klawisze
        let clean: Map<String, Value> = match serde_json::from_str(&s) {
            Ok(Value::Object(m)) => m.into_iter().filter(|(k, _)| KEYMAP.iter().any(|(n, _)| n == k)).collect(),
            _ => Map::new(),
        };
        QString::from(Value::Object(clean).to_string().as_str())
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
}
