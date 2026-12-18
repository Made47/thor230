import QtQuick

// Lietuvių (lt).
// Nowy język: skopiuj ten plik jako Lang_<kod>.qml (np. Lang_it.qml), zmień code, name
// i przetłumacz wartości. Klucze (lewa strona) to oryginalne teksty polskie - nie zmieniaj ich.
// Brakujące teksty zostaną pokazane po angielsku. Plik zostanie wykryty przy kompilacji.
QtObject {
    readonly property string code: "lt"
    readonly property string name: "Lietuvių"

    // tekst polski -> tłumaczenie
    readonly property var strings: ({
        "Thor 230 TKL Wireless – podświetlenie": "Thor 230 TKL Wireless – apšvietimas",
        "Efekt": "Efektas",
        "Własny (per-key)": "Pasirinktinis (per-key)",
        "Informacje o urządzeniu": "Įrenginio informacija",
        "Ustawienia": "Nustatymai",
        "Stan: nie odczytano": "Būsena: nenuskaityta",
        "Natężenie": "Ryškumas",
        "Prędkość": "Greitis",
        "Kolor": "Spalva",
        "Wybierz kolor": "Pasirinkite spalvą",
        "Wielokolorowy": "Daugiaspalvis",
        "Odczytaj z klawiatury": "Nuskaityti iš klaviatūros",
        "Zastosuj": "Taikyti",
        "Odśwież": "Atnaujinti",
        "Kolory innych efektów ustawione wcześniej w programie Genesis mogą wrócić do domyślnych przy pierwszej zmianie koloru z tego panelu.": "Kitų efektų spalvos, anksčiau nustatytos programoje Genesis, gali grįžti į numatytąsias, kai pirmą kartą pakeisite spalvą šiame skydelyje.",
        "Lewy przycisk (także przeciąganie): maluj klawisze. Prawy przycisk: pobierz kolor z klawisza. „Zastosuj” wysyła kolory i włącza tryb Własny.": "Kairysis mygtukas (ir tempimas): klavišų dažymas. Dešinysis mygtukas: paimti spalvą iš klavišo. „Taikyti“ išsiunčia spalvas ir įjungia Pasirinktinį režimą.",
        "Pędzel": "Teptukas",
        "Maluj grupę": "Nudažyti grupę",
        "Wyczyść": "Išvalyti",
        "Wczytaj…": "Įkelti…",
        "Zapisz…": "Įrašyti…",
        "Wczytaj układ": "Įkelti išdėstymą",
        "Zapisz układ": "Įrašyti išdėstymą",
        "Klawiatura (kabel USB)": "Klaviatūra (USB kabelis)",
        "Odbiornik 2.4 GHz (sterowanie nieobsługiwane)": "2,4 GHz imtuvas (valdymas nepalaikomas)",
        "Model": "Modelis",
        "Wersja firmware": "Programinės aparatinės įrangos versija",
        "Producent układu": "Lusto gamintojas",
        "Oprogramowanie": "Programinė įranga",
        "Wersja oprogramowania": "Programos versija",
        "Nie znaleziono klawiatury Thor 230 (ani odbiornika, ani kabla).": "Thor 230 klaviatūra nerasta (nei imtuvas, nei kabelis).",
        "magistrala": "magistralė",
        "urządzenie": "įrenginys",
        "odbiornik 2.4G": "2,4G imtuvas",
        "Język aplikacji": "Programos kalba",
        "Język": "Kalba",
        "Zmiana języka jest zapisywana i stosowana od razu.": "Kalbos pakeitimas išsaugomas ir pritaikomas iš karto.",
        "Błąd": "Klaida",
        "Stan: ": "Būsena: ",
        "natężenie": "ryškumas",
        "prędkość": "greitis",
        "wielokolorowy": "daugiaspalvis",
        "jeden kolor": "viena spalva",
        "Nie znaleziono klawiatury 331a:5023 na kablu USB (interfejs 1).\nPodłącz klawiaturę kablem - przez odbiornik 2.4 GHz sterowanie podświetleniem nie działa.": "Klaviatūra 331a:5023 nerasta USB kabeliu (1 sąsaja).\nPrijunkite klaviatūrą kabeliu – per 2,4 GHz imtuvą apšvietimo valdymas neveikia.",
        "Brak dostępu do {path}.\n\nDodaj regułę udev (raz):": "Nėra prieigos prie {path}.\n\nPridėkite udev taisyklę (vieną kartą):",
        "Błąd komunikacji z klawiaturą:": "Ryšio su klaviatūra klaida:",
        "Nieprawidłowe kolory klawiszy": "Netinkamos klavišų spalvos"
    })

    // numer efektu -> nazwa
    readonly property var effects: ({
        "0": "Išjungta",
        "1": "Statinis",
        "2": "Kvėpavimas",
        "3": "Neonas",
        "4": "Reakcija – spindulio pabėgimas",
        "5": "Lietaus lašai",
        "6": "Vaivorykštės žiedas",
        "7": "Reakcija – smūginė banga",
        "8": "Mirgančios žvaigždės",
        "9": "Reakcija – vienas klavišas",
        "10": "Gyvatė",
        "11": "Prismo",
        "12": "Reakcija – vienas klavišas 2",
        "13": "Sinusinė banga",
        "15": "Radaras",
        "16": "Kylanti vaivorykštė",
        "17": "Žydinti gėlė",
        "21": "Pasirinktinis (per-key)"
    })
}
