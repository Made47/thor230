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
    thorctl remap list [--all]               przemapowane klawisze (--all: wszystkie)
    thorctl remap set CAPSLOCK=ctrl F1=macro:1 ...   zmień i wyślij do klawiatury
    thorctl remap reset [KLAWISZ ...]        przywróć domyślne (wszystkie albo wybrane)
    thorctl remap apply                      wyślij zapisane przemapowanie ponownie
    thorctl macro list                       makra
    thorctl macro set [NR] NAZWA SEKWENCJA [--delay MS]
                                             np. macro set Kopiuj \"+ctrl c -ctrl\" (NR domyślnie 1)
    thorctl macro delete [NR]                usuń makro (klawisze z nim wracają do domyślnych)
    thorctl sleep [off|30s|1m|90s|2m|3m|4m|5m|10m|15m|20m]   uśpienie w trybie bezprzewodowym
    thorctl debounce [1-5]                   eliminacja drgań styków (bez wartości: pokaż)
    thorctl double-key [off|on|10-127]       „Podwójny klawisz”: ignoruj ponowne wciśnięcie przez N ms
    thorctl factory-reset --yes              przywróć ustawienia fabryczne (podświetlenie, klawisze, makra)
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
    thorctl status --json | jq .effect_name
    thorctl remap set capslock=ctrl f12=media:volup pause=off
    thorctl macro set Podpis \"P O Z D R O W I E N I A\" --delay 20 && thorctl remap set F1=macro:1

Akcje dla remap: A, ctrl+c, ctrl+shift+esc, leftshift, off (wyłączony), default, fn,
    media:volup|voldown|mute|playpause|stop|next|prev|mail|calc|browser|computer|wwwhome|wwwsearch,
    mouse:left|right|middle|back|forward, macro:1, macro:1x3 (3 powtórzenia)
Sekwencja makra: A B (stuknięcia), +CTRL C -CTRL (wciśnij / puść), 200ms (pauza po poprzednim)";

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
            v["debounce"] = json!(thor_core::hw::debounce(&b));
            v["sleep_seconds"] = json!(thor_core::hw::sleep(&b));
            v["double_key_ms"] = json!(thor_core::hw::double_key(&b));
            v["active_profile"] = json!(profiles::active());
            out.emit(v, || {
                println!("{}", describe(&b));
                println!("{}", hw_text(&b));
                println!("blok: {}", thor_core::hid::hex(&b));
            });
        }
        "effect" => cmd_effect(rest, dry, out)?,
        "perkey" => cmd_perkey(rest, dry, out)?,
        "profile" | "profiles" => cmd_profile(rest, dry, out)?,
        "remap" => cmd_remap(rest, dry, out)?,
        "macro" | "macros" => cmd_macro(rest, dry, out)?,
        "sleep" | "debounce" | "double-key" => cmd_hw(cmd, rest, dry, out)?,
        "factory-reset" => {
            if !rest.iter().any(|a| a == "--yes") {
                return Err(Error::Invalid(
                    "To przywróci ustawienia fabryczne: podświetlenie, kolory, przemapowanie klawiszy, makra, uśpienie \
                     i debounce. Potwierdź: thorctl factory-reset --yes"
                        .into(),
                ));
            }
            let dev = Device::open(dry)?;
            let a = thor_core::hw::factory_reset(&dev)?;
            if !out.json {
                println!("Przywrócono ustawienia fabryczne.");
            }
            print_applied(out, &a);
        }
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
                println!("  (przez odbiornik działa podświetlenie, uśpienie, debounce i podwójny klawisz;\n   przemapowanie klawiszy, makra i reset ustawień tylko na kablu)");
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

// ---------------------------------------------------------------- przemapowanie i makra

use thor_core::remap::{self, Action, Macro};

fn remap_json(changes: &BTreeMap<String, Action>, all: bool) -> Value {
    let mut km: Vec<_> = KEYMAP.to_vec();
    km.sort_by_key(|&(_, i)| i);
    Value::Array(
        km.iter()
            .filter(|(n, _)| all || changes.contains_key(*n))
            .map(|&(n, i)| {
                let a = changes.get(n).copied();
                json!({
                    "key": n,
                    "action": a.unwrap_or(Action::Default).to_string(),
                    "default": remap::default_action(i).to_string(),
                    "changed": a.is_some(),
                })
            })
            .collect(),
    )
}

fn send_remap(dry: bool, changes: &BTreeMap<String, Action>, macros: &BTreeMap<u8, Macro>) -> Result<(), Error> {
    let dev = Device::open(dry)?;
    remap::apply(&dev, changes, macros)
}

fn cmd_remap(args: &[String], dry: bool, out: &Out) -> Result<(), Error> {
    let sub = args.first().map(String::as_str).unwrap_or("list");
    let mut changes = remap::load_changes();
    let macros = remap::load_macros();
    match sub {
        "list" | "ls" => {
            let all = args.iter().any(|a| a == "--all");
            out.emit(remap_json(&changes, all), || {
                if changes.is_empty() && !all {
                    println!("Wszystkie klawisze działają domyślnie. Zmiana: thorctl remap set KLAWISZ=AKCJA");
                }
                let mut km: Vec<_> = KEYMAP.to_vec();
                km.sort_by_key(|&(_, i)| i);
                for (n, i) in km {
                    match changes.get(n) {
                        Some(a) => println!("* {n:12} -> {a}"),
                        None if all => println!("  {n:12} -> {}", remap::default_action(i)),
                        None => {}
                    }
                }
            });
        }
        "set" => {
            let items: Vec<&String> = args[1..].iter().filter(|a| !a.starts_with("--")).collect();
            if items.is_empty() {
                return Err(Error::Invalid("remap set KLAWISZ=AKCJA ...".into()));
            }
            for item in items {
                let (k, a) = item
                    .split_once('=')
                    .ok_or_else(|| Error::Invalid(format!("'{item}': oczekiwano KLAWISZ=AKCJA")))?;
                let keys = resolve_keys(k)?;
                let action: Action = a.parse()?;
                for i in keys {
                    let name = KEYMAP.iter().find(|&&(_, x)| x == i).map(|&(n, _)| n.to_string()).unwrap_or_default();
                    if action == Action::Default || action == remap::default_action(i) {
                        changes.remove(&name);
                    } else {
                        changes.insert(name, action);
                    }
                }
            }
            send_remap(dry, &changes, &macros)?;
            if !dry {
                remap::save_changes(&changes)?;
            }
            out.emit(remap_json(&changes, false), || {
                println!("Wysłano. Przemapowane klawisze:");
                for (k, a) in &changes {
                    println!("  {k:12} -> {a}");
                }
            });
        }
        "reset" => {
            let keys: Vec<&String> = args[1..].iter().filter(|a| !a.starts_with("--")).collect();
            if keys.is_empty() {
                changes.clear();
            } else {
                for k in keys {
                    for i in resolve_keys(k)? {
                        if let Some(&(n, _)) = KEYMAP.iter().find(|&&(_, x)| x == i) {
                            changes.remove(n);
                        }
                    }
                }
            }
            send_remap(dry, &changes, &macros)?;
            if !dry {
                remap::save_changes(&changes)?;
            }
            out.emit(remap_json(&changes, false), || println!("Przywrócono. Przemapowanych klawiszy: {}", changes.len()));
        }
        "apply" => {
            send_remap(dry, &changes, &macros)?;
            out.emit(remap_json(&changes, false), || println!("Wysłano zapisane przemapowanie ({} klawiszy).", changes.len()));
        }
        other => return Err(Error::Invalid(format!("Nieznane: remap {other}. Dostępne: list, set, reset, apply."))),
    }
    Ok(())
}

fn macro_json(id: u8, m: &Macro) -> Value {
    json!({ "id": id, "name": m.name, "sequence": m.sequence(), "events": m.events })
}

fn cmd_macro(args: &[String], dry: bool, out: &Out) -> Result<(), Error> {
    let sub = args.first().map(String::as_str).unwrap_or("list");
    let mut macros = remap::load_macros();
    let mut changes = remap::load_changes();
    // opcjonalny numer makra jako pierwszy argument
    let (id, rest): (u8, &[String]) = match args.get(1).and_then(|a| a.parse::<u8>().ok()) {
        Some(n) => (n, &args[2..]),
        None => (1, args.get(1..).unwrap_or(&[])),
    };
    if !(1..=remap::MACRO_SLOTS).contains(&id) {
        return Err(Error::Invalid("Na razie obsługiwane jest tylko makro nr 1.".into()));
    }
    match sub {
        "list" | "ls" | "show" => {
            let v: Vec<Value> = macros.iter().map(|(i, m)| macro_json(*i, m)).collect();
            out.emit(Value::Array(v), || {
                if macros.is_empty() {
                    println!("Brak makr. Nowe: thorctl macro set NAZWA \"A B C\"");
                }
                for (i, m) in &macros {
                    let keys: Vec<&String> = changes
                        .iter()
                        .filter(|(_, a)| matches!(a, Action::Macro { id, .. } if id == i))
                        .map(|(k, _)| k)
                        .collect();
                    let on = if keys.is_empty() {
                        "nieprzypisane".to_string()
                    } else {
                        keys.iter().map(|k| k.as_str()).collect::<Vec<_>>().join(", ")
                    };
                    println!("{i}: {} ({on})\n   {}", m.name, m.sequence());
                }
            });
        }
        "set" => {
            let delay = opt(args, "--delay")?
                .map(|s| s.parse::<u16>())
                .transpose()
                .map_err(|_| Error::Invalid("--delay: liczba ms 0-65535".into()))?
                .unwrap_or(20);
            let plain: Vec<&String> = {
                let mut v = vec![];
                let mut skip = false;
                for a in rest {
                    if skip {
                        skip = false;
                        continue;
                    }
                    if a == "--delay" {
                        skip = true;
                        continue;
                    }
                    v.push(a);
                }
                v
            };
            let [name, seq] = plain[..] else {
                return Err(Error::Invalid("macro set [NR] NAZWA \"SEKWENCJA\" [--delay MS]".into()));
            };
            let m = Macro::from_sequence(name, seq, delay)?;
            macros.insert(id, m.clone());
            // wysyłamy od razu, jeśli makro jest już gdzieś przypisane
            let assigned = changes.values().any(|a| matches!(a, Action::Macro { id: x, .. } if *x == id));
            if assigned {
                send_remap(dry, &changes, &macros)?;
            }
            if !dry {
                remap::save_macros(&macros)?;
            }
            out.emit(macro_json(id, &m), || {
                println!("Makro {id}: {} (zdarzenia: {})", m.name, m.events.len());
                if !assigned {
                    println!("Przypisz je do klawisza: thorctl remap set F1=macro:{id}");
                }
            });
        }
        "delete" | "rm" => {
            if macros.remove(&id).is_none() {
                return Err(Error::Invalid(format!("Nie ma makra {id}.")));
            }
            let before = changes.len();
            changes.retain(|_, a| !matches!(a, Action::Macro { id: x, .. } if *x == id));
            if changes.len() != before {
                send_remap(dry, &changes, &macros)?;
            }
            if !dry {
                remap::save_macros(&macros)?;
                remap::save_changes(&changes)?;
            }
            out.emit(json!({"deleted": id}), || println!("Usunięto makro {id}."));
        }
        other => return Err(Error::Invalid(format!("Nieznane: macro {other}. Dostępne: list, set, delete."))),
    }
    Ok(())
}

fn hw_text(b: &Config) -> String {
    format!(
        "debounce {}, uśpienie {}, podwójny klawisz {}",
        thor_core::hw::debounce(b),
        thor_core::hw::sleep_text(thor_core::hw::sleep(b)),
        thor_core::hw::double_key(b).map_or("off".to_string(), |ms| format!("{ms} ms"))
    )
}

fn cmd_hw(cmd: &str, args: &[String], dry: bool, out: &Out) -> Result<(), Error> {
    use thor_core::hw::{self, HwChange};
    let show = |b: &Config| {
        json!({
            "debounce": hw::debounce(b),
            "sleep": hw::sleep_text(hw::sleep(b)),
            "sleep_seconds": hw::sleep(b),
            "double_key_ms": hw::double_key(b),
        })
    };
    // wartość sprawdzana przed otwarciem klawiatury
    let change = match args.iter().find(|a| !a.starts_with("--")) {
        None => None,
        Some(v) if cmd == "sleep" => Some(HwChange { sleep: Some(hw::parse_sleep(v)?), ..Default::default() }),
        Some(v) if cmd == "double-key" => {
            let dk = match v.to_lowercase().as_str() {
                "off" | "0" => None,
                "on" => Some(10),
                n => Some(
                    n.trim_end_matches("ms")
                        .parse::<u8>()
                        .ok()
                        .filter(|ms| hw::DOUBLE_KEY_RANGE.contains(ms))
                        .ok_or_else(|| Error::Invalid("Podwójny klawisz: off, on albo 10-127 (ms).".into()))?,
                ),
            };
            Some(HwChange { double_key: Some(dk), ..Default::default() })
        }
        Some(v) => {
            let d = v.parse::<u8>().ok().filter(|d| (1..=5).contains(d)).ok_or_else(|| Error::Invalid("Debounce: 1-5".into()))?;
            Some(HwChange { debounce: Some(d), ..Default::default() })
        }
    };
    let dev = Device::open(dry)?;
    let Some(change) = change else {
        let b = dev.read_cfg()?;
        out.emit(show(&b), || println!("{}", hw_text(&b)));
        return Ok(());
    };
    let a = hw::apply(&dev, change)?;
    let mut j = show(&a.after);
    j["backup"] = json!(a.backup.as_ref().map(|p| p.display().to_string()));
    out.emit(j, || {
        println!("{}", hw_text(&a.after));
        if let Some(b) = &a.backup {
            println!("Kopia konfiguracji: {}", b.display());
        }
    });
    Ok(())
}
