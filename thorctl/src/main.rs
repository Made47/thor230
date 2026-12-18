//! thorctl – sterowanie podświetleniem Genesis Thor 230 TKL Wireless z terminala (Linux).

#[cfg(target_os = "linux")]
mod map;

use std::path::Path;
use std::process::ExitCode;

use thor_core::effects::resolve_effect;
use thor_core::{
    apply_effect, apply_perkey, describe, device_info, effect, load_backup, parse_rgb, resolve_keys, restore,
    ColorChoice, Device, Error, Rgb, EFFECTS, GROUPS, KEYMAP, PERKEY_SLOTS, VERSION,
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
    thorctl map [--from N] [--timeout S]     mapowanie indeks -> klawisz (tylko Linux, wymaga dostępu do /dev/input)
    thorctl restore PLIK                     przywróć blok konfiguracji z kopii (~/.config/thorctl/backup-*.bin)
    thorctl --version

Opcja --dry-run (w dowolnym miejscu): pokaż ramki, nic nie wysyłaj.
Przykłady:
    thorctl effect oddychajacy --speed 2 --color ff00ff
    thorctl effect statyczny --multicolor
    thorctl perkey set all=202020 wasd=ff0000 arrows=0000ff";

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let dry = take_flag(&mut args, "--dry-run");
    match run(&args, dry) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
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

fn print_applied(a: &thor_core::Applied) {
    println!("przed: {}", describe(&a.before));
    println!("po:    {}", describe(&a.after));
    if let Some(b) = &a.backup {
        println!("Kopia konfiguracji: {}", b.display());
    }
}

fn run(args: &[String], dry: bool) -> Result<(), Error> {
    let Some(cmd) = args.first() else {
        println!("{USAGE}");
        return Ok(());
    };
    let rest = &args[1..];
    match cmd.as_str() {
        "-h" | "--help" | "help" => println!("{USAGE}"),
        "--version" | "-V" => println!("thorctl {VERSION}"),
        "info" => cmd_info(),
        "effects" => cmd_effects(),
        "keys" => cmd_keys(),
        "status" => {
            let dev = Device::open(dry)?;
            let b = dev.read_cfg()?;
            println!("{}", describe(&b));
            println!("blok: {}", thor_core::hid::hex(&b));
        }
        "effect" => cmd_effect(rest, dry)?,
        "perkey" => cmd_perkey(rest, dry)?,
        "restore" => {
            let p = rest.first().ok_or_else(|| Error::Invalid("restore PLIK".into()))?;
            let saved = load_backup(Path::new(p))?;
            let dev = Device::open(dry)?;
            println!("przywracam: {}", describe(&saved));
            print_applied(&restore(&dev, &saved)?);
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

fn cmd_info() {
    let devs = device_info();
    if devs.is_empty() {
        println!("Nie znaleziono klawiatury Thor 230 (ani odbiornika, ani kabla).");
    }
    for d in devs {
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
}

fn cmd_effects() {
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
}

fn cmd_keys() {
    let mut km: Vec<_> = KEYMAP.to_vec();
    km.sort_by_key(|&(_, i)| i);
    for (n, i) in km {
        println!("{i:3}  {n}");
    }
    println!("\nGrupy: {}", GROUPS.iter().map(|g| g.0).collect::<Vec<_>>().join(", "));
    println!(
        "Aliasy: {}",
        thor_core::ALIASES.iter().map(|a| a.0).collect::<Vec<_>>().join(", ")
    );
}

fn cmd_effect(args: &[String], dry: bool) -> Result<(), Error> {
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
        if speed.is_some() && info.params && !info.speed {
            println!("uwaga: efekt „{}” nie ma regulacji prędkości w programie Genesis", info.name_pl);
        }
        if choice != ColorChoice::Keep && info.params && !info.color {
            println!("uwaga: efekt „{}” nie ma koloru w programie Genesis", info.name_pl);
        }
    }
    let dev = Device::open(dry)?;
    print_applied(&apply_effect(&dev, eff, brightness, speed, choice)?);
    Ok(())
}

fn cmd_perkey(args: &[String], dry: bool) -> Result<(), Error> {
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
    print_applied(&apply_perkey(&dev, &keys)?);
    Ok(())
}
