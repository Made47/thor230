import QtQuick

// Polski (pl).
// Nowy język: skopiuj ten plik jako Lang_<kod>.qml (np. Lang_it.qml), zmień code, name
// i przetłumacz wartości. Klucze (lewa strona) to oryginalne teksty polskie - nie zmieniaj ich.
// Brakujące teksty zostaną pokazane po angielsku. Plik zostanie wykryty przy kompilacji.
QtObject {
    readonly property string code: "pl"
    readonly property string name: "Polski"

    // tekst polski -> tłumaczenie
    readonly property var strings: ({
        // polski jest językiem źródłowym - teksty bez zmian
    })

    // numer efektu -> nazwa
    readonly property var effects: ({
        "0": "Wyłączony",
        "1": "Statyczny",
        "2": "Oddychający",
        "3": "Neonowy",
        "4": "Reakcja - ucieczka wiązki",
        "5": "Krople deszczu",
        "6": "Tęczowy pierścień",
        "7": "Reakcja - fala uderzeniowa",
        "8": "Mrugające gwiazdy",
        "9": "Reakcja - pojedynczy klawisz",
        "10": "Wąż",
        "11": "Prismo",
        "12": "Reakcja - pojedynczy klawisz 2",
        "13": "Fala sinusoidalna",
        "15": "Radar",
        "16": "Wznosząca tęcza",
        "17": "Rozkwitający kwiat",
        "21": "Własny (per-key)"
    })
}
