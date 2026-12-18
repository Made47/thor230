import QtQuick

// English (en).
// Nowy język: skopiuj ten plik jako Lang_<kod>.qml (np. Lang_it.qml), zmień code, name
// i przetłumacz wartości. Klucze (lewa strona) to oryginalne teksty polskie - nie zmieniaj ich.
// Brakujące teksty zostaną pokazane po angielsku. Plik zostanie wykryty przy kompilacji.
QtObject {
    readonly property string code: "en"
    readonly property string name: "English"

    // tekst polski -> tłumaczenie
    readonly property var strings: ({
        "Thor 230 TKL Wireless – podświetlenie": "Thor 230 TKL Wireless – lighting",
        "Efekt": "Effect",
        "Własny (per-key)": "Custom (per-key)",
        "Informacje o urządzeniu": "Device information",
        "Ustawienia": "Settings",
        "Stan: nie odczytano": "State: not read yet",
        "Natężenie": "Brightness",
        "Prędkość": "Speed",
        "Kolor": "Color",
        "Wybierz kolor": "Choose color",
        "Wielokolorowy": "Multicolor",
        "Odczytaj z klawiatury": "Read from keyboard",
        "Zastosuj": "Apply",
        "Odśwież": "Refresh",
        "Kolory innych efektów ustawione wcześniej w programie Genesis mogą wrócić do domyślnych przy pierwszej zmianie koloru z tego panelu.": "Colors of other effects set earlier in the Genesis software may revert to defaults the first time you change a color from this panel.",
        "Lewy przycisk (także przeciąganie): maluj klawisze. Prawy przycisk: pobierz kolor z klawisza. „Zastosuj” wysyła kolory i włącza tryb Własny.": "Left button (also drag): paint keys. Right button: pick color from a key. “Apply” sends the colors and switches to Custom mode.",
        "Pędzel": "Brush",
        "Maluj grupę": "Paint group",
        "Wyczyść": "Clear",
        "Wczytaj…": "Load…",
        "Zapisz…": "Save…",
        "Wczytaj układ": "Load layout",
        "Zapisz układ": "Save layout",
        "Klawiatura (kabel USB)": "Keyboard (USB cable)",
        "Odbiornik 2.4 GHz (sterowanie nieobsługiwane)": "2.4 GHz receiver (control not supported)",
        "Model": "Model",
        "Wersja firmware": "Firmware version",
        "Producent układu": "Chip vendor",
        "Oprogramowanie": "Software",
        "Wersja oprogramowania": "Software version",
        "Nie znaleziono klawiatury Thor 230 (ani odbiornika, ani kabla).": "No Thor 230 keyboard found (neither receiver nor cable).",
        "magistrala": "bus",
        "urządzenie": "device",
        "odbiornik 2.4G": "2.4G receiver",
        "Język aplikacji": "Application language",
        "Język": "Language",
        "Zmiana języka jest zapisywana i stosowana od razu.": "The language change is saved and applied immediately.",
        "Błąd": "Error",
        "Stan: ": "State: ",
        "natężenie": "brightness",
        "prędkość": "speed",
        "wielokolorowy": "multicolor",
        "jeden kolor": "single color",
        "Nie znaleziono klawiatury 331a:5023 na kablu USB (interfejs 1).\nPodłącz klawiaturę kablem - przez odbiornik 2.4 GHz sterowanie podświetleniem nie działa.": "Keyboard 331a:5023 not found on the USB cable (interface 1).\nConnect the keyboard with the cable - lighting control does not work through the 2.4 GHz receiver.",
        "Brak dostępu do {path}.\n\nDodaj regułę udev (raz):": "No access to {path}.\n\nAdd a udev rule (once):",
        "Błąd komunikacji z klawiaturą:": "Keyboard communication error:",
        "Nieprawidłowe kolory klawiszy": "Invalid key colors"
    })

    // numer efektu -> nazwa
    readonly property var effects: ({
        "0": "OFF",
        "1": "Static",
        "2": "Breathing",
        "3": "Neon",
        "4": "Reactive - beam escape",
        "5": "Raindrops",
        "6": "Rainbow ring",
        "7": "Reactive - shockwave",
        "8": "Twinkling stars",
        "9": "Reactive - single key",
        "10": "Snake",
        "11": "Prismo",
        "12": "Reactive - single key 2",
        "13": "Sine wave",
        "15": "Radar",
        "16": "Rising rainbow",
        "17": "Blooming flower",
        "21": "Custom (per-key)"
    })
}
