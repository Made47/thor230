import QtQuick

// Magyar (hu).
// Nowy język: skopiuj ten plik jako Lang_<kod>.qml (np. Lang_it.qml), zmień code, name
// i przetłumacz wartości. Klucze (lewa strona) to oryginalne teksty polskie - nie zmieniaj ich.
// Brakujące teksty zostaną pokazane po angielsku. Plik zostanie wykryty przy kompilacji.
QtObject {
    readonly property string code: "hu"
    readonly property string name: "Magyar"

    // tekst polski -> tłumaczenie
    readonly property var strings: ({
        "Thor 230 TKL Wireless – podświetlenie": "Thor 230 TKL Wireless – világítás",
        "Efekt": "Effekt",
        "Własny (per-key)": "Egyéni (per-key)",
        "Informacje o urządzeniu": "Eszközinformáció",
        "Ustawienia": "Beállítások",
        "Stan: nie odczytano": "Állapot: nincs beolvasva",
        "Natężenie": "Fényerő",
        "Prędkość": "Sebesség",
        "Kolor": "Szín",
        "Wybierz kolor": "Szín kiválasztása",
        "Wielokolorowy": "Többszínű",
        "Odczytaj z klawiatury": "Beolvasás a billentyűzetről",
        "Zastosuj": "Alkalmaz",
        "Odśwież": "Frissítés",
        "Kolory innych efektów ustawione wcześniej w programie Genesis mogą wrócić do domyślnych przy pierwszej zmianie koloru z tego panelu.": "A Genesis programban korábban beállított többi effekt színe visszaállhat az alapértelmezettre, amikor először módosít színt ebből a panelből.",
        "Lewy przycisk (także przeciąganie): maluj klawisze. Prawy przycisk: pobierz kolor z klawisza. „Zastosuj” wysyła kolory i włącza tryb Własny.": "Bal gomb (húzással is): billentyűk színezése. Jobb gomb: szín átvétele egy billentyűről. Az „Alkalmaz” elküldi a színeket és bekapcsolja az Egyéni módot.",
        "Pędzel": "Ecset",
        "Maluj grupę": "Csoport színezése",
        "Wyczyść": "Törlés",
        "Wczytaj…": "Betöltés…",
        "Zapisz…": "Mentés…",
        "Wczytaj układ": "Elrendezés betöltése",
        "Zapisz układ": "Elrendezés mentése",
        "Klawiatura (kabel USB)": "Billentyűzet (USB-kábel)",
        "Odbiornik 2.4 GHz (sterowanie nieobsługiwane)": "2,4 GHz-es vevő (a vezérlés nem támogatott)",
        "Model": "Modell",
        "Wersja firmware": "Firmware-verzió",
        "Producent układu": "Chipgyártó",
        "Oprogramowanie": "Szoftver",
        "Wersja oprogramowania": "Szoftververzió",
        "Nie znaleziono klawiatury Thor 230 (ani odbiornika, ani kabla).": "Nem található Thor 230 billentyűzet (sem vevő, sem kábel).",
        "magistrala": "busz",
        "urządzenie": "eszköz",
        "odbiornik 2.4G": "2,4G vevő",
        "Język aplikacji": "Alkalmazás nyelve",
        "Język": "Nyelv",
        "Zmiana języka jest zapisywana i stosowana od razu.": "A nyelvváltás mentésre kerül és azonnal érvényes.",
        "Błąd": "Hiba",
        "Stan: ": "Állapot: ",
        "natężenie": "fényerő",
        "prędkość": "sebesség",
        "wielokolorowy": "többszínű",
        "jeden kolor": "egy szín",
        "Nie znaleziono klawiatury 331a:5023 na kablu USB (interfejs 1).\nPodłącz klawiaturę kablem - przez odbiornik 2.4 GHz sterowanie podświetleniem nie działa.": "A 331a:5023 billentyűzet nem található az USB-kábelen (1. interfész).\nCsatlakoztassa a billentyűzetet kábellel – a 2,4 GHz-es vevőn keresztül a világítás vezérlése nem működik.",
        "Brak dostępu do {path}.\n\nDodaj regułę udev (raz):": "Nincs hozzáférés: {path}.\n\nAdjon hozzá egy udev-szabályt (egyszer):",
        "Błąd komunikacji z klawiaturą:": "Hiba a billentyűzettel való kommunikációban:",
        "Nieprawidłowe kolory klawiszy": "Érvénytelen billentyűszínek"
    })

    // numer efektu -> nazwa
    readonly property var effects: ({
        "0": "Ki",
        "1": "Statikus",
        "2": "Lélegző",
        "3": "Neon",
        "4": "Reakció – sugár menekülése",
        "5": "Esőcseppek",
        "6": "Szivárványgyűrű",
        "7": "Reakció – lökéshullám",
        "8": "Pislákoló csillagok",
        "9": "Reakció – egy billentyű",
        "10": "Kígyó",
        "11": "Prismo",
        "12": "Reakció – egy billentyű 2",
        "13": "Szinuszhullám",
        "15": "Radar",
        "16": "Emelkedő szivárvány",
        "17": "Nyíló virág",
        "21": "Egyéni (per-key)"
    })
}
