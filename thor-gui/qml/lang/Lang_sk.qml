import QtQuick

// Slovenčina (sk).
// Nowy język: skopiuj ten plik jako Lang_<kod>.qml (np. Lang_it.qml), zmień code, name
// i przetłumacz wartości. Klucze (lewa strona) to oryginalne teksty polskie - nie zmieniaj ich.
// Brakujące teksty zostaną pokazane po angielsku. Plik zostanie wykryty przy kompilacji.
QtObject {
    readonly property string code: "sk"
    readonly property string name: "Slovenčina"

    // tekst polski -> tłumaczenie
    readonly property var strings: ({
        "Thor 230 TKL Wireless – podświetlenie": "Thor 230 TKL Wireless – podsvietenie",
        "Efekt": "Efekt",
        "Własny (per-key)": "Vlastný (per-key)",
        "Informacje o urządzeniu": "Informácie o zariadení",
        "Ustawienia": "Nastavenia",
        "Stan: nie odczytano": "Stav: nenačítané",
        "Natężenie": "Jas",
        "Prędkość": "Rýchlosť",
        "Kolor": "Farba",
        "Wybierz kolor": "Vyberte farbu",
        "Wielokolorowy": "Viacfarebný",
        "Odczytaj z klawiatury": "Načítať z klávesnice",
        "Zastosuj": "Použiť",
        "Odśwież": "Obnoviť",
        "Kolory innych efektów ustawione wcześniej w programie Genesis mogą wrócić do domyślnych przy pierwszej zmianie koloru z tego panelu.": "Farby ostatných efektov nastavené skôr v programe Genesis sa môžu pri prvej zmene farby z tohto panela vrátiť na predvolené.",
        "Lewy przycisk (także przeciąganie): maluj klawisze. Prawy przycisk: pobierz kolor z klawisza. „Zastosuj” wysyła kolory i włącza tryb Własny.": "Ľavé tlačidlo (aj ťahanie): farbenie klávesov. Pravé tlačidlo: prevzatie farby z klávesu. „Použiť“ odošle farby a zapne režim Vlastný.",
        "Pędzel": "Štetec",
        "Maluj grupę": "Zafarbiť skupinu",
        "Wyczyść": "Vymazať",
        "Wczytaj…": "Načítať…",
        "Zapisz…": "Uložiť…",
        "Wczytaj układ": "Načítať rozloženie",
        "Zapisz układ": "Uložiť rozloženie",
        "Klawiatura (kabel USB)": "Klávesnica (USB kábel)",
        "Odbiornik 2.4 GHz (sterowanie nieobsługiwane)": "Prijímač 2,4 GHz (ovládanie nie je podporované)",
        "Model": "Model",
        "Wersja firmware": "Verzia firmvéru",
        "Producent układu": "Výrobca čipu",
        "Oprogramowanie": "Softvér",
        "Wersja oprogramowania": "Verzia softvéru",
        "Nie znaleziono klawiatury Thor 230 (ani odbiornika, ani kabla).": "Klávesnica Thor 230 sa nenašla (ani prijímač, ani kábel).",
        "magistrala": "zbernica",
        "urządzenie": "zariadenie",
        "odbiornik 2.4G": "prijímač 2,4G",
        "Język aplikacji": "Jazyk aplikácie",
        "Język": "Jazyk",
        "Zmiana języka jest zapisywana i stosowana od razu.": "Zmena jazyka sa uloží a použije okamžite.",
        "Błąd": "Chyba",
        "Stan: ": "Stav: ",
        "natężenie": "jas",
        "prędkość": "rýchlosť",
        "wielokolorowy": "viacfarebný",
        "jeden kolor": "jedna farba",
        "Nie znaleziono klawiatury 331a:5023 na kablu USB (interfejs 1).\nPodłącz klawiaturę kablem - przez odbiornik 2.4 GHz sterowanie podświetleniem nie działa.": "Klávesnica 331a:5023 sa nenašla na USB kábli (rozhranie 1).\nPripojte klávesnicu káblom – cez prijímač 2,4 GHz ovládanie podsvietenia nefunguje.",
        "Brak dostępu do {path}.\n\nDodaj regułę udev (raz):": "Žiadny prístup k {path}.\n\nPridajte pravidlo udev (raz):",
        "Błąd komunikacji z klawiaturą:": "Chyba komunikácie s klávesnicou:",
        "Nieprawidłowe kolory klawiszy": "Neplatné farby klávesov"
    })

    // numer efektu -> nazwa
    readonly property var effects: ({
        "0": "Vypnuté",
        "1": "Statický",
        "2": "Dýchanie",
        "3": "Neón",
        "4": "Reakcia – únik lúča",
        "5": "Kvapky dažďa",
        "6": "Dúhový prstenec",
        "7": "Reakcia – rázová vlna",
        "8": "Blikajúce hviezdy",
        "9": "Reakcia – jeden kláves",
        "10": "Had",
        "11": "Prismo",
        "12": "Reakcia – jeden kláves 2",
        "13": "Sínusová vlna",
        "15": "Radar",
        "16": "Stúpajúca dúha",
        "17": "Rozkvitajúci kvet",
        "21": "Vlastný (per-key)"
    })
}
