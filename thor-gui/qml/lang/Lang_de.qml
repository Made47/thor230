import QtQuick

// Deutsch (de).
// Nowy język: skopiuj ten plik jako Lang_<kod>.qml (np. Lang_it.qml), zmień code, name
// i przetłumacz wartości. Klucze (lewa strona) to oryginalne teksty polskie - nie zmieniaj ich.
// Brakujące teksty zostaną pokazane po angielsku. Plik zostanie wykryty przy kompilacji.
QtObject {
    readonly property string code: "de"
    readonly property string name: "Deutsch"

    // tekst polski -> tłumaczenie
    readonly property var strings: ({
        "Thor 230 TKL Wireless – podświetlenie": "Thor 230 TKL Wireless – Beleuchtung",
        "Efekt": "Effekt",
        "Własny (per-key)": "Benutzerdefiniert (per-key)",
        "Informacje o urządzeniu": "Geräteinformationen",
        "Ustawienia": "Einstellungen",
        "Stan: nie odczytano": "Status: nicht gelesen",
        "Natężenie": "Helligkeit",
        "Prędkość": "Geschwindigkeit",
        "Kolor": "Farbe",
        "Wybierz kolor": "Farbe wählen",
        "Wielokolorowy": "Mehrfarbig",
        "Odczytaj z klawiatury": "Von Tastatur lesen",
        "Zastosuj": "Übernehmen",
        "Odśwież": "Aktualisieren",
        "Kolory innych efektów ustawione wcześniej w programie Genesis mogą wrócić do domyślnych przy pierwszej zmianie koloru z tego panelu.": "Farben anderer Effekte, die zuvor in der Genesis-Software eingestellt wurden, können beim ersten Ändern einer Farbe in diesem Fenster auf die Standardwerte zurückgesetzt werden.",
        "Lewy przycisk (także przeciąganie): maluj klawisze. Prawy przycisk: pobierz kolor z klawisza. „Zastosuj” wysyła kolory i włącza tryb Własny.": "Linke Maustaste (auch Ziehen): Tasten einfärben. Rechte Maustaste: Farbe einer Taste übernehmen. „Übernehmen“ sendet die Farben und schaltet in den Modus Benutzerdefiniert.",
        "Pędzel": "Pinsel",
        "Maluj grupę": "Gruppe einfärben",
        "Wyczyść": "Leeren",
        "Wczytaj…": "Laden…",
        "Zapisz…": "Speichern…",
        "Wczytaj układ": "Layout laden",
        "Zapisz układ": "Layout speichern",
        "Klawiatura (kabel USB)": "Tastatur (USB-Kabel)",
        "Odbiornik 2.4 GHz (sterowanie nieobsługiwane)": "2,4-GHz-Empfänger (Steuerung nicht unterstützt)",
        "Model": "Modell",
        "Wersja firmware": "Firmware-Version",
        "Producent układu": "Chiphersteller",
        "Oprogramowanie": "Software",
        "Wersja oprogramowania": "Softwareversion",
        "Nie znaleziono klawiatury Thor 230 (ani odbiornika, ani kabla).": "Keine Thor-230-Tastatur gefunden (weder Empfänger noch Kabel).",
        "magistrala": "Bus",
        "urządzenie": "Gerät",
        "odbiornik 2.4G": "2,4G-Empfänger",
        "Język aplikacji": "Sprache der Anwendung",
        "Język": "Sprache",
        "Zmiana języka jest zapisywana i stosowana od razu.": "Die Sprachänderung wird gespeichert und sofort übernommen.",
        "Błąd": "Fehler",
        "Stan: ": "Status: ",
        "natężenie": "Helligkeit",
        "prędkość": "Geschwindigkeit",
        "wielokolorowy": "mehrfarbig",
        "jeden kolor": "eine Farbe",
        "Nie znaleziono klawiatury 331a:5023 na kablu USB (interfejs 1).\nPodłącz klawiaturę kablem - przez odbiornik 2.4 GHz sterowanie podświetleniem nie działa.": "Tastatur 331a:5023 am USB-Kabel nicht gefunden (Schnittstelle 1).\nSchließe die Tastatur per Kabel an – über den 2,4-GHz-Empfänger funktioniert die Beleuchtungssteuerung nicht.",
        "Brak dostępu do {path}.\n\nDodaj regułę udev (raz):": "Kein Zugriff auf {path}.\n\nFüge eine udev-Regel hinzu (einmalig):",
        "Błąd komunikacji z klawiaturą:": "Kommunikationsfehler mit der Tastatur:",
        "Nieprawidłowe kolory klawiszy": "Ungültige Tastenfarben"
    })

    // numer efektu -> nazwa
    readonly property var effects: ({
        "0": "Aus",
        "1": "Statisch",
        "2": "Atmen",
        "3": "Neon",
        "4": "Reaktiv – Strahlflucht",
        "5": "Regentropfen",
        "6": "Regenbogenring",
        "7": "Reaktiv – Schockwelle",
        "8": "Funkelnde Sterne",
        "9": "Reaktiv – einzelne Taste",
        "10": "Schlange",
        "11": "Prismo",
        "12": "Reaktiv – einzelne Taste 2",
        "13": "Sinuswelle",
        "15": "Radar",
        "16": "Aufsteigender Regenbogen",
        "17": "Erblühende Blume",
        "21": "Benutzerdefiniert (per-key)"
    })
}
