//! Efekty podświetlenia (numery odczytane z nagrań programu Genesis).

#[derive(Debug, Clone, Copy)]
pub struct EffectInfo {
    pub id: u8,
    pub name_pl: &'static str,
    pub name_en: &'static str,
    /// Ma suwak prędkości.
    pub speed: bool,
    /// Ma kolor i „Wielokolorowy”.
    pub color: bool,
    /// Ma jakiekolwiek ustawienia (natężenie itd.).
    pub params: bool,
}

const fn e(id: u8, name_pl: &'static str, name_en: &'static str, speed: bool, color: bool, params: bool) -> EffectInfo {
    EffectInfo { id, name_pl, name_en, speed, color, params }
}

/// 0x0E nie występuje w programie Genesis; po ustawieniu klawiatura nic nie świeci.
pub const EFFECTS: &[EffectInfo] = &[
    e(0x00, "Wyłączony", "OFF", false, false, false),
    e(0x01, "Statyczny", "Static", false, true, true),
    e(0x02, "Oddychający", "Breathing", true, true, true),
    e(0x03, "Neonowy", "Neon", true, false, true),
    e(0x04, "Reakcja - ucieczka wiązki", "Reactive - beam escape", true, true, true),
    e(0x05, "Krople deszczu", "Raindrops", true, true, true),
    e(0x06, "Tęczowy pierścień", "Rainbow ring", true, true, true),
    e(0x07, "Reakcja - fala uderzeniowa", "Reactive - shockwave", true, true, true),
    e(0x08, "Mrugające gwiazdy", "Twinkling stars", true, true, true),
    e(0x09, "Reakcja - pojedynczy klawisz", "Reactive - single key", true, true, true),
    e(0x0A, "Wąż", "Snake", true, true, true),
    e(0x0B, "Prismo", "Prismo", true, true, true),
    e(0x0C, "Reakcja - pojedynczy klawisz 2", "Reactive - single key 2", true, true, true),
    e(0x0D, "Fala sinusoidalna", "Sine wave", true, true, true),
    e(0x0F, "Radar", "Radar", true, false, true),
    e(0x10, "Wznosząca tęcza", "Rising rainbow", true, false, true),
    e(0x11, "Rozkwitający kwiat", "Blooming flower", true, false, true),
    e(0x15, "Własny (per-key)", "Custom (per-key)", false, false, false),
];

pub fn effect(id: u8) -> Option<&'static EffectInfo> {
    EFFECTS.iter().find(|e| e.id == id)
}

/// Uproszczenie nazwy: małe litery, bez polskich znaków i separatorów.
pub fn fold(t: &str) -> String {
    t.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'ą' => 'a',
            'ć' => 'c',
            'ę' => 'e',
            'ł' => 'l',
            'ń' => 'n',
            'ó' => 'o',
            'ś' => 's',
            'ź' | 'ż' => 'z',
            c => c,
        })
        .filter(|c| c.is_ascii_alphanumeric())
        .collect()
}

/// Numer, pełna nazwa albo jednoznaczny początek nazwy (PL lub EN).
pub fn resolve_effect(arg: &str) -> Result<u8, String> {
    let a = arg.trim();
    if let Some(h) = a.strip_prefix("0x").or_else(|| a.strip_prefix("0X")) {
        if let Ok(n) = u8::from_str_radix(h, 16) {
            return Ok(n);
        }
    }
    if let Ok(n) = a.parse::<u8>() {
        return Ok(n);
    }
    let want = fold(a);
    if want.is_empty() {
        return Err("pusta nazwa efektu".into());
    }
    if let Some(e) = EFFECTS.iter().find(|e| fold(e.name_pl) == want || fold(e.name_en) == want) {
        return Ok(e.id);
    }
    let hits: Vec<_> = EFFECTS
        .iter()
        .filter(|e| fold(e.name_pl).starts_with(&want) || fold(e.name_en).starts_with(&want))
        .collect();
    if hits.len() == 1 {
        return Ok(hits[0].id);
    }
    let names: Vec<String> = EFFECTS.iter().map(|e| format!("{}={}", e.id, fold(e.name_pl))).collect();
    Err(format!(
        "Efekt '{arg}' {}. Dostępne: {}",
        if hits.is_empty() { "nieznany" } else { "niejednoznaczny" },
        names.join(", ")
    ))
}
