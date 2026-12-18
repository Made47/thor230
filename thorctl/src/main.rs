//! thorctl – sterowanie podświetleniem Genesis Thor 230 TKL Wireless z terminala.

#[cfg(target_os = "linux")]
mod map;

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use serde_json::{json, Value};
use thor_core::effects::resolve_effect;
use thor_core::{
    apply_effect, apply_perkey, describe, device_info, effect, effect_color, effect_state, load_backup, load_colors,
    parse_rgb, profiles, resolve_keys, restore, rgb_hex, Applied, ColorChoice, Config, Device, Error, Profile, Rgb,
    EFFECTS, GROUPS, KEYMAP, PERKEY_SLOTS, VERSION,
};

const USAGE: &str = "\
thorctl – sterowanie podświetleniem Genesis Thor 230 TKL Wireless (klawiatura na kablu USB)

Użycie:
    thorctl info                             model, wersja firmware, wersja programu
    thorctl status                           bieżący efekt i blok konfiguracji
    thorctl effects                          lista efektów
    thorctl effect NAZWA|NR [--brightness 0-4] [--speed 0-4] [--color RRGGBB | --multicolor] [--force]
    thorctl perkey fill RRGGBB               tryb Własny, wszystkie klawisze jednym kolorem
    thorctl perkey set A=ff0000 wasd=00ff00  tryb Własny, wybrane klawisze (kolejne nadpisują wcześniejsze)
    thorctl keys                             nazwy klawiszy, grup i aliasów
    thorctl profile list                     zapisane profile (* = ostatnio użyty)
    thorctl profile show NAZWA               ustawienia profilu
    thorctl profile save NAZWA               zapisz bieżący stan klawiatury jako profil
    thorctl profile apply NAZWA              wyślij profil do klawiatury
    thorctl profile rename STARA NOWA
    thorctl profile delete NAZWA
    thorctl map [--from N] [--timeout S]     mapowanie indeks -> klawisz (tylko Linux, wymaga dostępu do /dev/input)
    thorctl restore PLIK                     przywróć blok konfiguracji z kopii (~/.config/thorctl/backup-*.bin)
    thorctl --version

Opcje (w dowolnym miejscu):
    --dry-run   pokaż ramki, nic nie wysyłaj
    --json      wynik jako JSON (do skryptów); błąd: {\"error\": \"...\"} i kod wyjścia 1
Przykłady:
    thorctl effect oddychajacy --speed 2 --color ff00ff
    thorctl effect statyczny --multicolor
    thorctl perkey set all=202020 wasd=ff0000 arrows=0000ff
    thorctl profile save Gry && thorctl profile apply Gry
    thorctl status --json | jq .effect_name";

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let dry = take_flag(&mut args, "--dry-run");
    let json = take_flag(&mut args, "--json");
    let out = Out { json };
    match run(&args, dry, &out) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            if json {
                println!("{}", json!({ "error": e.to_string() }));
            } else {
                eprintln!("{e}");
            }
            ExitCode::FAILURE
        }
    }
}

/// Tryb wyjścia: tekst dla człowieka albo jeden obiekt JSON.
struct Out {
    json: bool,
}

impl Out {
    fn emit(&self, value: Value, text: impl FnOnce()) {
        if self.json {
            println!("{}", serde_json::to_string_pretty(&value).unwrap_or_default());
        } else {
            text();
        }
    }
}

fn take_flag(args: &mut Vec<String>, flag: &str) -> bool {
    let before = args.len();
    args.retain(|a| a != flag);
    args.len() != before
}

fn opt(args: &[String], name: &str) -> Result<Option<String>, Error> {
    match args.iter().position(|a| a == name) {
        None => Ok(None),
        Some(i) => args
            .get(i + 1)
            .cloned()
            .map(Some)
            .ok_or_else(|| Error::Invalid(format!("{name}: brak wartości"))),
    }
}

fn num04(v: Option<String>, what: &str) -> Result<Option<u8>, Error> {
    match v {
        None => Ok(None),
        Some(s) => match s.parse::<u8>() {
            Ok(n) if n <= 4 => Ok(Some(n)),
            _ => Err(Error::Invalid(format!("{what}: dozwolone 0-4 (tyle pokazuje program Genesis)"))),
        },
    }
}

// ---------------------------------------------------------------- JSON

fn effect_name_en(id: u8) -> String {
    effect(id).map(|e| e.name_en.to_string()).unwrap_or_else(|| format!("Effect {id}"))
}

fn state_json(b: &Config) -> Value {
    let st = effect_state(b);
    let info = effect(st.effect);
    let mut v = json!({
        "effect": st.effect,
        "effect_name": effect_name_en(st.effect),
        "effect_name_pl": info.map(|e| e.name_pl).unwrap_or(""),
        "custom": st.custom,
        "description": describe(b),
    });
    if thor_core::has_params(st.effect) {
        v["brightness"] = json!(st.brightness);
        if info.is_none_or(|i| i.speed) {
            v["speed"] = json!(st.speed);
        }
        if info.is_none_or(|i| i.color) {
            v["multicolor"] = json!(st.multicolor);
            let c = effect_color(&load_colors(), st.effect);
            if !st.multicolor && c != [0, 0, 0] {
                v["color"] = json!(rgb_hex(c));
            }
        }
    }
    v
}

fn applied_json(a: &Applied) -> Value {
    json!({
        "before": state_json(&a.before),
        "after": state_json(&a.after),
        "backup": a.backup.as_ref().map(|p| p.display().to_string()),
    })
}

fn print_applied(out: &Out, a: &Applied) {
    out.emit(applied_json(a), || {
        println!("przed: {}", describe(&a.before));
        println!("po:    {}", describe(&a.after));
        if let Some(b) = &a.backup {
            println!("Kopia konfiguracji: {}", b.display());
        }
    });
}

// ---------------------------------------------------------------- polecenia

fn run(args: &[String], dry: bool, out: &Out) -> Result<(), Error> {
    let Some(cmd) = args.first() else {
        println!("{USAGE}");
        return Ok(());
    };
    let rest = &args[1..];
    match cmd.as_str() {
        "-h" | "--help" | "help" => println!("{USAGE}"),
        "--version" | "-V" => out.emit(json!({ "version": VERSION }), || println!("thorctl {VERSION}")),
        "info" => cmd_info(out),
        "effects" => cmd_effects(out),
        "keys" => cmd_keys(out),
        "status" => {
            let dev = Device::open(dry)?;
            let b = dev.read_cfg()?;
            let mut v = state_json(&b);
            v["block"] = json!(thor_core::hid::hex(&b).replace(' ', ""));
            v["active_profile"] = json!(profiles::active());
            out.emit(v, || {
                println!("{}", describe(&b));
                println!("blok: {}", thor_core::hid::hex(&b));
            });
        }
        "effect" => cmd_effect(rest, dry, out)?,
        "perkey" => cmd_perkey(rest, dry, out)?,
        "profile" | "profiles" => cmd_profile(rest, dry, out)?,
        "restore" => {
            let p = rest.first().ok_or_else(|| Error::Invalid("restore PLIK".into()))?;
            let saved = load_backup(Path::new(p))?;
            let dev = Device::open(dry)?;
            if !out.json {
                println!("przywracam: {}", describe(&saved));
            }
            print_applied(out, &restore(&dev, &saved)?);
        }
        "map" => {
            let from = opt(rest, "--from")?.map(|s| s.parse::<u8>()).transpose().map_err(|_| Error::Invalid("--from: liczba".into()))?;
            let timeout = opt(rest, "--timeout")?
                .map(|s| s.parse::<f32>())
                .transpose()
                .map_err(|_| Error::Invalid("--timeout: liczba sekund".into()))?;
            #[cfg(target_os = "linux")]
            {
                let dev = Device::open(dry)?;
                map::run(&dev, from.unwrap_or(0), timeout.unwrap_or(4.0))?;
            }
            #[cfg(not(target_os = "linux"))]
            {
                let _ = (from, timeout);
                return Err(Error::Invalid("Polecenie map działa tylko na Linuksie (mapa klawiszy jest już wbudowana).".into()));
            }
        }
        other => return Err(Error::Invalid(format!("Nieznane polecenie '{other}'.\n\n{USAGE}"))),
    }
    Ok(())
}

fn cmd_info(out: &Out) {
    let devs = device_info();
    let v = json!({
        "version": VERSION,
        "devices": devs.iter().map(|d| json!({
            "connection": if d.is_cable { "usb" } else { "receiver" },
            "supported": d.is_cable,
            "model": d.model,
            "vendor": d.vendor,
            "vid": format!("{:04x}", d.vid),
            "pid": format!("{:04x}", d.pid),
            "bcd": d.bcd,
            "firmware": d.firmware,
            "usb_speed_mbps": d.speed_mbps,
            "bus": d.bus,
            "devnum": d.devnum,
        })).collect::<Vec<_>>(),
    });
    out.emit(v, || {
        if devs.is_empty() {
            println!("Nie znaleziono klawiatury Thor 230 (ani odbiornika, ani kabla).");
        }
        for d in &devs {
            println!("[{}]", d.connection_pl());
            println!("  {:18} {}", "model", d.model);
            println!(
                "  {:18} {} ({})",
                "wersja firmware",
                d.firmware,
                if d.is_cable { "USB" } else { "odbiornik 2.4G" }
            );
            println!("  {:18} {}", "producent układu", d.vendor);
            println!("  {:18} {:04x}:{:04x}", "VID:PID", d.vid, d.pid);
            println!("  {:18} {}", "bcdDevice", d.bcd);
            if !d.bus.is_empty() {
                println!("  {:18} {} Mb/s, magistrala {} urządzenie {}", "USB", d.speed_mbps, d.bus, d.devnum);
            }
            if !d.is_cable {
                println!("  (przez odbiornik 2.4 GHz sterowanie podświetleniem nie działa)");
            }
        }
        println!("\nWersja oprogramowania (thorctl): V{VERSION}");
    });
}

fn cmd_effects(out: &Out) {
    let v: Vec<Value> = EFFECTS
        .iter()
        .map(|e| json!({"id": e.id, "name": e.name_en, "name_pl": e.name_pl, "params": e.params, "speed": e.speed, "color": e.color}))
        .collect();
    out.emit(Value::Array(v), || {
        for e in EFFECTS {
            let mut extra = vec![];
            if e.params && !e.speed {
                extra.push("bez prędkości");
            }
            if e.params && !e.color {
                extra.push("bez koloru");
            }
            let extra = if extra.is_empty() { String::new() } else { format!("  ({})", extra.join(", ")) };
            println!("{:3}  {}{extra}", e.id, e.name_pl);
        }
    });
}

fn cmd_keys(out: &Out) {
    let mut km: Vec<_> = KEYMAP.to_vec();
    km.sort_by_key(|&(_, i)| i);
    let groups: BTreeMap<&str, Vec<&str>> =
        GROUPS.iter().map(|(g, _)| (*g, thor_core::keymap::group_keys(g).unwrap_or_default())).collect();
    let v = json!({
        "keys": km.iter().map(|(n, i)| json!({"name": n, "index": i})).collect::<Vec<_>>(),
        "groups": groups,
        "aliases": thor_core::ALIASES.iter().map(|(a, t)| (a.to_string(), json!(t))).collect::<serde_json::Map<_, _>>(),
    });
    out.emit(v, || {
        for (n, i) in &km {
            println!("{i:3}  {n}");
        }
        println!("\nGrupy: {}", GROUPS.iter().map(|g| g.0).collect::<Vec<_>>().join(", "));
        println!("Aliasy: {}", thor_core::ALIASES.iter().map(|a| a.0).collect::<Vec<_>>().join(", "));
    });
}

fn cmd_effect(args: &[String], dry: bool, out: &Out) -> Result<(), Error> {
    let name = args.first().ok_or_else(|| Error::Invalid("effect NAZWA|NR".into()))?;
    let eff = resolve_effect(name).map_err(Error::Invalid)?;
    if effect(eff).is_none() && !args.iter().any(|a| a == "--force") {
        return Err(Error::Invalid(format!(
            "Efekt {eff} nie występuje w programie Genesis (np. 14 = wszystko zgaszone). \
             Lista: thorctl effects. Aby mimo to wysłać, dodaj --force."
        )));
    }
    let brightness = num04(opt(args, "--brightness")?, "natężenie")?;
    let speed = num04(opt(args, "--speed")?, "prędkość")?;
    let color = opt(args, "--color")?;
    let multi = args.iter().any(|a| a == "--multicolor");
    let choice = match (color, multi) {
        (Some(_), true) => return Err(Error::Invalid("--color i --multicolor wykluczają się".into())),
        (Some(c), false) => ColorChoice::Single(parse_rgb(&c)?),
        (None, true) => ColorChoice::Multicolor,
        (None, false) => ColorChoice::Keep,
    };
    if let Some(info) = effect(eff) {
        if !out.json && speed.is_some() && info.params && !info.speed {
            println!("uwaga: efekt „{}” nie ma regulacji prędkości w programie Genesis", info.name_pl);
        }
        if !out.json && choice != ColorChoice::Keep && info.params && !info.color {
            println!("uwaga: efekt „{}” nie ma koloru w programie Genesis", info.name_pl);
        }
    }
    let dev = Device::open(dry)?;
    print_applied(out, &apply_effect(&dev, eff, brightness, speed, choice)?);
    Ok(())
}

fn cmd_perkey(args: &[String], dry: bool, out: &Out) -> Result<(), Error> {
    let mut colors: Vec<Option<Rgb>> = vec![None; PERKEY_SLOTS];
    match args.first().map(String::as_str) {
        Some("fill") => {
            let rgb = parse_rgb(args.get(1).ok_or_else(|| Error::Invalid("perkey fill RRGGBB".into()))?)?;
            colors.iter_mut().for_each(|c| *c = Some(rgb));
        }
        Some("set") => {
            for item in args[1..].iter().filter(|a| !a.starts_with("--")) {
                let (key, col) = item
                    .rsplit_once('=')
                    .ok_or_else(|| Error::Invalid(format!("'{item}': oczekiwano KLAWISZ=RRGGBB")))?;
                let rgb = parse_rgb(col)?;
                for i in resolve_keys(key)? {
                    colors[i as usize] = Some(rgb);
                }
            }
        }
        _ => return Err(Error::Invalid("perkey fill RRGGBB | perkey set KLAWISZ=RRGGBB ...".into())),
    }
    let keys: Vec<(u8, Rgb)> = colors
        .iter()
        .enumerate()
        .filter_map(|(i, c)| c.map(|c| (i as u8, c)))
        .collect();
    let dev = Device::open(dry)?;
    let a = apply_perkey(&dev, &keys)?;
    if !dry {
        // zapamiętaj kolory (GUI i „profile save” je odczytują) - tylko klawisze z nazwą, bez zgaszonych
        let named: BTreeMap<String, String> = KEYMAP
            .iter()
            .filter_map(|&(n, i)| colors[i as usize].filter(|c| *c != [0, 0, 0]).map(|c| (n.to_string(), rgb_hex(c))))
            .collect();
        profiles::save_perkey_state(&named);
    }
    print_applied(out, &a);
    Ok(())
}

fn profile_json(p: &Profile, active: Option<&str>) -> Value {
    let mut v = serde_json::to_value(p).unwrap_or(Value::Null);
    v["effect_name"] = json!(effect_name_en(p.effect));
    v["active"] = json!(active.is_some_and(|a| a.eq_ignore_ascii_case(&p.name)));
    v
}

fn profile_text(p: &Profile) -> String {
    let info = effect(p.effect);
    let mut s = info.map(|e| e.name_pl.to_string()).unwrap_or_else(|| format!("efekt {}", p.effect));
    if p.effect == thor_core::CUSTOM_EFFECT {
        s += &format!(" – {} klawiszy", p.keys.len());
    } else if thor_core::has_params(p.effect) {
        let mut parts = vec![format!("natężenie {}", p.brightness)];
        if info.is_none_or(|i| i.speed) {
            parts.push(format!("prędkość {}", p.speed));
        }
        if info.is_none_or(|i| i.color) {
            parts.push(if p.multicolor {
                "wielokolorowy".into()
            } else if p.color.is_empty() {
                "kolor bez zmian".into()
            } else {
                format!("kolor {}", p.color)
            });
        }
        s += &format!(" – {}", parts.join(", "));
    }
    s
}

fn cmd_profile(args: &[String], dry: bool, out: &Out) -> Result<(), Error> {
    let sub = args.first().map(String::as_str).unwrap_or("list");
    let name = || -> Result<String, Error> {
        let n = args[1..].join(" ");
        if n.trim().is_empty() {
            Err(Error::Invalid(format!("profile {sub} NAZWA")))
        } else {
            Ok(n)
        }
    };
    let active = profiles::active();
    match sub {
        "list" | "ls" => {
            let list = profiles::list();
            let v: Vec<Value> = list.iter().map(|p| profile_json(p, active.as_deref())).collect();
            out.emit(Value::Array(v), || {
                if list.is_empty() {
                    println!("Brak profili. Zapisz bieżący stan: thorctl profile save NAZWA");
                }
                for p in &list {
                    let mark = if active.as_deref().is_some_and(|a| a.eq_ignore_ascii_case(&p.name)) { "*" } else { " " };
                    println!("{mark} {:20} {}", p.name, profile_text(p));
                }
            });
        }
        "show" => {
            let p = profiles::load(&name()?)?;
            out.emit(profile_json(&p, active.as_deref()), || {
                println!("{}: {}", p.name, profile_text(&p));
                if !p.keys.is_empty() {
                    let ks: Vec<String> = p.keys.iter().map(|(k, v)| format!("{k}={v}")).collect();
                    println!("  {}", ks.join(" "));
                }
                println!("  plik: {}", profiles::profiles_dir().join(format!("{}.json", profiles::file_stem(&p.name))).display());
            });
        }
        "save" => {
            let n = name()?;
            let dev = Device::open(dry)?;
            let p = Profile::from_state(&n, &dev.read_cfg()?);
            let path = profiles::save(&p)?;
            profiles::set_active(&p.name);
            let mut v = profile_json(&p, Some(&p.name));
            v["file"] = json!(path.display().to_string());
            out.emit(v, || println!("Zapisano profil „{}”: {}\n  {}", p.name, profile_text(&p), path.display()));
        }
        "apply" | "load" | "use" => {
            let p = profiles::load(&name()?)?;
            let dev = Device::open(dry)?;
            let a = profiles::apply(&dev, &p)?;
            if !out.json {
                println!("profil: {}", p.name);
            }
            print_applied(out, &a);
        }
        "rename" | "mv" => {
            let (old, new) = match args.get(1..) {
                Some([o, n]) => (o.clone(), n.clone()),
                _ => return Err(Error::Invalid("profile rename STARA NOWA (nazwy ze spacjami w cudzysłowie)".into())),
            };
            profiles::rename(&old, &new)?;
            out.emit(json!({"renamed": old, "to": new}), || println!("„{old}” → „{new}”"));
        }
        "delete" | "rm" => {
            let n = name()?;
            profiles::delete(&n)?;
            out.emit(json!({"deleted": n}), || println!("Usunięto profil „{n}”."));
        }
        other => return Err(Error::Invalid(format!("Nieznane: profile {other}. Dostępne: list, show, save, apply, rename, delete."))),
    }
    Ok(())
}
