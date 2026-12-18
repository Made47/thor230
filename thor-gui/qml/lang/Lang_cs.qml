import QtQuick

// Čeština (cs).
// Nowy język: skopiuj ten plik jako Lang_<kod>.qml (np. Lang_it.qml), zmień code, name
// i przetłumacz wartości. Klucze (lewa strona) to oryginalne teksty polskie - nie zmieniaj ich.
// Brakujące teksty zostaną pokazane po angielsku. Plik zostanie wykryty przy kompilacji.
QtObject {
    readonly property string code: "cs"
    readonly property string name: "Čeština"

    // tekst polski -> tłumaczenie
    readonly property var strings: ({
        "Thor 230 TKL Wireless – podświetlenie": "Thor 230 TKL Wireless – podsvícení",
        "Efekt": "Efekt",
        "Własny (per-key)": "Vlastní (per-key)",
        "Informacje o urządzeniu": "Informace o zařízení",
        "Ustawienia": "Nastavení",
        "Stan: nie odczytano": "Stav: nenačteno",
        "Natężenie": "Jas",
        "Prędkość": "Rychlost",
        "Kolor": "Barva",
        "Wybierz kolor": "Vyberte barvu",
        "Wielokolorowy": "Vícebarevný",
        "Odczytaj z klawiatury": "Načíst z klávesnice",
        "Zastosuj": "Použít",
        "Odśwież": "Obnovit",
        "Kolory innych efektów ustawione wcześniej w programie Genesis mogą wrócić do domyślnych przy pierwszej zmianie koloru z tego panelu.": "Barvy ostatních efektů nastavené dříve v programu Genesis se mohou při první změně barvy z tohoto panelu vrátit na výchozí.",
        "Lewy przycisk (także przeciąganie): maluj klawisze. Prawy przycisk: pobierz kolor z klawisza. „Zastosuj” wysyła kolory i włącza tryb Własny.": "Levé tlačítko (i tažení): barvení kláves. Pravé tlačítko: převzetí barvy z klávesy. „Použít“ odešle barvy a zapne režim Vlastní.",
        "Pędzel": "Štětec",
        "Maluj grupę": "Obarvit skupinu",
        "Wyczyść": "Vymazat",
        "Wczytaj…": "Načíst…",
        "Zapisz…": "Uložit…",
        "Wczytaj układ": "Načíst rozložení",
        "Zapisz układ": "Uložit rozložení",
        "Klawiatura (kabel USB)": "Klávesnice (USB kabel)",
        "Odbiornik 2.4 GHz (sterowanie nieobsługiwane)": "Přijímač 2,4 GHz (ovládání není podporováno)",
        "Model": "Model",
        "Wersja firmware": "Verze firmwaru",
        "Producent układu": "Výrobce čipu",
        "Oprogramowanie": "Software",
        "Wersja oprogramowania": "Verze softwaru",
        "Nie znaleziono klawiatury Thor 230 (ani odbiornika, ani kabla).": "Klávesnice Thor 230 nebyla nalezena (ani přijímač, ani kabel).",
        "magistrala": "sběrnice",
        "urządzenie": "zařízení",
        "odbiornik 2.4G": "přijímač 2,4G",
        "Język aplikacji": "Jazyk aplikace",
        "Język": "Jazyk",
        "Zmiana języka jest zapisywana i stosowana od razu.": "Změna jazyka se uloží a použije okamžitě.",
        "Błąd": "Chyba",
        "Stan: ": "Stav: ",
        "natężenie": "jas",
        "prędkość": "rychlost",
        "wielokolorowy": "vícebarevný",
        "jeden kolor": "jedna barva",
        "Nie znaleziono klawiatury 331a:5023 na kablu USB (interfejs 1).\nPodłącz klawiaturę kablem - przez odbiornik 2.4 GHz sterowanie podświetleniem nie działa.": "Klávesnice 331a:5023 nebyla nalezena na USB kabelu (rozhraní 1).\nPřipojte klávesnici kabelem – přes přijímač 2,4 GHz ovládání podsvícení nefunguje.",
        "Brak dostępu do {path}.\n\nDodaj regułę udev (raz):": "Žádný přístup k {path}.\n\nPřidejte pravidlo udev (jednou):",
        "Błąd komunikacji z klawiaturą:": "Chyba komunikace s klávesnicí:",
        "Nieprawidłowe kolory klawiszy": "Neplatné barvy kláves"
    })

    // numer efektu -> nazwa
    readonly property var effects: ({
        "0": "Vypnuto",
        "1": "Statický",
        "2": "Dýchání",
        "3": "Neon",
        "4": "Reakce – únik paprsku",
        "5": "Kapky deště",
        "6": "Duhový prstenec",
        "7": "Reakce – rázová vlna",
        "8": "Blikající hvězdy",
        "9": "Reakce – jedna klávesa",
        "10": "Had",
        "11": "Prismo",
        "12": "Reakce – jedna klávesa 2",
        "13": "Sinusová vlna",
        "15": "Radar",
        "16": "Stoupající duha",
        "17": "Rozkvétající květ",
        "21": "Vlastní (per-key)"
    })
}
