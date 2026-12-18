import QtQuick

// Nederlands (nl).
// Nowy język: skopiuj ten plik jako Lang_<kod>.qml (np. Lang_it.qml), zmień code, name
// i przetłumacz wartości. Klucze (lewa strona) to oryginalne teksty polskie - nie zmieniaj ich.
// Brakujące teksty zostaną pokazane po angielsku. Plik zostanie wykryty przy kompilacji.
QtObject {
    readonly property string code: "nl"
    readonly property string name: "Nederlands"

    // tekst polski -> tłumaczenie
    readonly property var strings: ({
        "Thor 230 TKL Wireless – podświetlenie": "Thor 230 TKL Wireless – verlichting",
        "Efekt": "Effect",
        "Własny (per-key)": "Aangepast (per-key)",
        "Informacje o urządzeniu": "Apparaatinformatie",
        "Ustawienia": "Instellingen",
        "Stan: nie odczytano": "Status: niet gelezen",
        "Natężenie": "Helderheid",
        "Prędkość": "Snelheid",
        "Kolor": "Kleur",
        "Wybierz kolor": "Kies een kleur",
        "Wielokolorowy": "Meerkleurig",
        "Odczytaj z klawiatury": "Uitlezen van toetsenbord",
        "Zastosuj": "Toepassen",
        "Odśwież": "Vernieuwen",
        "Kolory innych efektów ustawione wcześniej w programie Genesis mogą wrócić do domyślnych przy pierwszej zmianie koloru z tego panelu.": "Kleuren van andere effecten die eerder in de Genesis-software zijn ingesteld, kunnen terugkeren naar de standaardwaarden wanneer je voor het eerst een kleur wijzigt vanuit dit paneel.",
        "Lewy przycisk (także przeciąganie): maluj klawisze. Prawy przycisk: pobierz kolor z klawisza. „Zastosuj” wysyła kolory i włącza tryb Własny.": "Linkerknop (ook slepen): toetsen kleuren. Rechterknop: kleur van een toets overnemen. „Toepassen” verstuurt de kleuren en schakelt de modus Aangepast in.",
        "Pędzel": "Penseel",
        "Maluj grupę": "Groep kleuren",
        "Wyczyść": "Wissen",
        "Wczytaj…": "Laden…",
        "Zapisz…": "Opslaan…",
        "Wczytaj układ": "Indeling laden",
        "Zapisz układ": "Indeling opslaan",
        "Klawiatura (kabel USB)": "Toetsenbord (USB-kabel)",
        "Odbiornik 2.4 GHz (sterowanie nieobsługiwane)": "2,4 GHz-ontvanger (bediening niet ondersteund)",
        "Model": "Model",
        "Wersja firmware": "Firmwareversie",
        "Producent układu": "Chipfabrikant",
        "Oprogramowanie": "Software",
        "Wersja oprogramowania": "Softwareversie",
        "Nie znaleziono klawiatury Thor 230 (ani odbiornika, ani kabla).": "Geen Thor 230-toetsenbord gevonden (geen ontvanger en geen kabel).",
        "magistrala": "bus",
        "urządzenie": "apparaat",
        "odbiornik 2.4G": "2,4G-ontvanger",
        "Język aplikacji": "Taal van de applicatie",
        "Język": "Taal",
        "Zmiana języka jest zapisywana i stosowana od razu.": "De taalwijziging wordt opgeslagen en direct toegepast.",
        "Błąd": "Fout",
        "Stan: ": "Status: ",
        "natężenie": "helderheid",
        "prędkość": "snelheid",
        "wielokolorowy": "meerkleurig",
        "jeden kolor": "één kleur",
        "Nie znaleziono klawiatury 331a:5023 na kablu USB (interfejs 1).\nPodłącz klawiaturę kablem - przez odbiornik 2.4 GHz sterowanie podświetleniem nie działa.": "Toetsenbord 331a:5023 niet gevonden op de USB-kabel (interface 1).\nSluit het toetsenbord aan met de kabel – via de 2,4 GHz-ontvanger werkt de verlichtingsbediening niet.",
        "Brak dostępu do {path}.\n\nDodaj regułę udev (raz):": "Geen toegang tot {path}.\n\nVoeg een udev-regel toe (eenmalig):",
        "Błąd komunikacji z klawiaturą:": "Communicatiefout met het toetsenbord:",
        "Nieprawidłowe kolory klawiszy": "Ongeldige toetskleuren"
    })

    // numer efektu -> nazwa
    readonly property var effects: ({
        "0": "Uit",
        "1": "Statisch",
        "2": "Ademen",
        "3": "Neon",
        "4": "Reactief – ontsnappende straal",
        "5": "Regendruppels",
        "6": "Regenboogring",
        "7": "Reactief – schokgolf",
        "8": "Twinkelende sterren",
        "9": "Reactief – enkele toets",
        "10": "Slang",
        "11": "Prismo",
        "12": "Reactief – enkele toets 2",
        "13": "Sinusgolf",
        "15": "Radar",
        "16": "Stijgende regenboog",
        "17": "Bloeiende bloem",
        "21": "Aangepast (per-key)"
    })
}
