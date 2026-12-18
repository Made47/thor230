import QtQuick

// Română (ro).
// Nowy język: skopiuj ten plik jako Lang_<kod>.qml (np. Lang_it.qml), zmień code, name
// i przetłumacz wartości. Klucze (lewa strona) to oryginalne teksty polskie - nie zmieniaj ich.
// Brakujące teksty zostaną pokazane po angielsku. Plik zostanie wykryty przy kompilacji.
QtObject {
    readonly property string code: "ro"
    readonly property string name: "Română"

    // tekst polski -> tłumaczenie
    readonly property var strings: ({
        "Thor 230 TKL Wireless – podświetlenie": "Thor 230 TKL Wireless – iluminare",
        "Efekt": "Efect",
        "Własny (per-key)": "Personalizat (per-key)",
        "Informacje o urządzeniu": "Informații despre dispozitiv",
        "Ustawienia": "Setări",
        "Stan: nie odczytano": "Stare: necitită",
        "Natężenie": "Luminozitate",
        "Prędkość": "Viteză",
        "Kolor": "Culoare",
        "Wybierz kolor": "Alegeți culoarea",
        "Wielokolorowy": "Multicolor",
        "Odczytaj z klawiatury": "Citește de pe tastatură",
        "Zastosuj": "Aplică",
        "Odśwież": "Reîmprospătează",
        "Kolory innych efektów ustawione wcześniej w programie Genesis mogą wrócić do domyślnych przy pierwszej zmianie koloru z tego panelu.": "Culorile altor efecte setate anterior în programul Genesis pot reveni la valorile implicite la prima schimbare de culoare din acest panou.",
        "Lewy przycisk (także przeciąganie): maluj klawisze. Prawy przycisk: pobierz kolor z klawisza. „Zastosuj” wysyła kolory i włącza tryb Własny.": "Butonul stâng (și tragere): colorează tastele. Butonul drept: preia culoarea unei taste. „Aplică” trimite culorile și activează modul Personalizat.",
        "Pędzel": "Pensulă",
        "Maluj grupę": "Colorează grupul",
        "Wyczyść": "Șterge",
        "Wczytaj…": "Încarcă…",
        "Zapisz…": "Salvează…",
        "Wczytaj układ": "Încarcă aranjamentul",
        "Zapisz układ": "Salvează aranjamentul",
        "Klawiatura (kabel USB)": "Tastatură (cablu USB)",
        "Odbiornik 2.4 GHz (sterowanie nieobsługiwane)": "Receptor 2,4 GHz (control neacceptat)",
        "Model": "Model",
        "Wersja firmware": "Versiune firmware",
        "Producent układu": "Producător cip",
        "Oprogramowanie": "Software",
        "Wersja oprogramowania": "Versiune software",
        "Nie znaleziono klawiatury Thor 230 (ani odbiornika, ani kabla).": "Tastatura Thor 230 nu a fost găsită (nici receptorul, nici cablul).",
        "magistrala": "magistrala",
        "urządzenie": "dispozitivul",
        "odbiornik 2.4G": "receptor 2,4G",
        "Język aplikacji": "Limba aplicației",
        "Język": "Limbă",
        "Zmiana języka jest zapisywana i stosowana od razu.": "Schimbarea limbii este salvată și aplicată imediat.",
        "Błąd": "Eroare",
        "Stan: ": "Stare: ",
        "natężenie": "luminozitate",
        "prędkość": "viteză",
        "wielokolorowy": "multicolor",
        "jeden kolor": "o singură culoare",
        "Nie znaleziono klawiatury 331a:5023 na kablu USB (interfejs 1).\nPodłącz klawiaturę kablem - przez odbiornik 2.4 GHz sterowanie podświetleniem nie działa.": "Tastatura 331a:5023 nu a fost găsită pe cablul USB (interfața 1).\nConectați tastatura prin cablu – prin receptorul 2,4 GHz controlul iluminării nu funcționează.",
        "Brak dostępu do {path}.\n\nDodaj regułę udev (raz):": "Fără acces la {path}.\n\nAdăugați o regulă udev (o singură dată):",
        "Błąd komunikacji z klawiaturą:": "Eroare de comunicare cu tastatura:",
        "Nieprawidłowe kolory klawiszy": "Culori de taste nevalide"
    })

    // numer efektu -> nazwa
    readonly property var effects: ({
        "0": "Oprit",
        "1": "Static",
        "2": "Respirație",
        "3": "Neon",
        "4": "Reacție – evadarea razei",
        "5": "Picături de ploaie",
        "6": "Inel curcubeu",
        "7": "Reacție – undă de șoc",
        "8": "Stele sclipitoare",
        "9": "Reacție – o singură tastă",
        "10": "Șarpe",
        "11": "Prismo",
        "12": "Reacție – o singură tastă 2",
        "13": "Undă sinusoidală",
        "15": "Radar",
        "16": "Curcubeu ascendent",
        "17": "Floare care înflorește",
        "21": "Personalizat (per-key)"
    })
}
