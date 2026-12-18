import QtQuick

// Български (bg).
// Nowy język: skopiuj ten plik jako Lang_<kod>.qml (np. Lang_it.qml), zmień code, name
// i przetłumacz wartości. Klucze (lewa strona) to oryginalne teksty polskie - nie zmieniaj ich.
// Brakujące teksty zostaną pokazane po angielsku. Plik zostanie wykryty przy kompilacji.
QtObject {
    readonly property string code: "bg"
    readonly property string name: "Български"

    // tekst polski -> tłumaczenie
    readonly property var strings: ({
        "Thor 230 TKL Wireless – podświetlenie": "Thor 230 TKL Wireless – подсветка",
        "Efekt": "Ефект",
        "Własny (per-key)": "Персонализиран (per-key)",
        "Informacje o urządzeniu": "Информация за устройството",
        "Ustawienia": "Настройки",
        "Stan: nie odczytano": "Състояние: не е прочетено",
        "Natężenie": "Яркост",
        "Prędkość": "Скорост",
        "Kolor": "Цвят",
        "Wybierz kolor": "Изберете цвят",
        "Wielokolorowy": "Многоцветен",
        "Odczytaj z klawiatury": "Прочитане от клавиатурата",
        "Zastosuj": "Приложи",
        "Odśwież": "Обнови",
        "Kolory innych efektów ustawione wcześniej w programie Genesis mogą wrócić do domyślnych przy pierwszej zmianie koloru z tego panelu.": "Цветовете на други ефекти, зададени по-рано в програмата Genesis, може да се върнат към стандартните при първата промяна на цвят от този панел.",
        "Lewy przycisk (także przeciąganie): maluj klawisze. Prawy przycisk: pobierz kolor z klawisza. „Zastosuj” wysyła kolory i włącza tryb Własny.": "Ляв бутон (и влачене): оцветяване на клавиши. Десен бутон: взимане на цвят от клавиш. „Приложи“ изпраща цветовете и включва режим „Персонализиран“.",
        "Pędzel": "Четка",
        "Maluj grupę": "Оцвети група",
        "Wyczyść": "Изчисти",
        "Wczytaj…": "Зареди…",
        "Zapisz…": "Запази…",
        "Wczytaj układ": "Зареждане на подредба",
        "Zapisz układ": "Запазване на подредба",
        "Klawiatura (kabel USB)": "Клавиатура (USB кабел)",
        "Odbiornik 2.4 GHz (sterowanie nieobsługiwane)": "Приемник 2,4 GHz (управлението не се поддържа)",
        "Model": "Модел",
        "Wersja firmware": "Версия на фърмуера",
        "Producent układu": "Производител на чипа",
        "Oprogramowanie": "Софтуер",
        "Wersja oprogramowania": "Версия на софтуера",
        "Nie znaleziono klawiatury Thor 230 (ani odbiornika, ani kabla).": "Не е намерена клавиатура Thor 230 (нито приемник, нито кабел).",
        "magistrala": "шина",
        "urządzenie": "устройство",
        "odbiornik 2.4G": "приемник 2,4G",
        "Język aplikacji": "Език на приложението",
        "Język": "Език",
        "Zmiana języka jest zapisywana i stosowana od razu.": "Промяната на езика се запазва и прилага веднага.",
        "Błąd": "Грешка",
        "Stan: ": "Състояние: ",
        "natężenie": "яркост",
        "prędkość": "скорост",
        "wielokolorowy": "многоцветен",
        "jeden kolor": "един цвят",
        "Nie znaleziono klawiatury 331a:5023 na kablu USB (interfejs 1).\nPodłącz klawiaturę kablem - przez odbiornik 2.4 GHz sterowanie podświetleniem nie działa.": "Клавиатурата 331a:5023 не е намерена на USB кабела (интерфейс 1).\nСвържете клавиатурата с кабел – през приемника 2,4 GHz управлението на подсветката не работи.",
        "Brak dostępu do {path}.\n\nDodaj regułę udev (raz):": "Няма достъп до {path}.\n\nДобавете udev правило (еднократно):",
        "Błąd komunikacji z klawiaturą:": "Грешка при комуникацията с клавиатурата:",
        "Nieprawidłowe kolory klawiszy": "Невалидни цветове на клавишите"
    })

    // numer efektu -> nazwa
    readonly property var effects: ({
        "0": "Изключено",
        "1": "Статичен",
        "2": "Дишане",
        "3": "Неон",
        "4": "Реакция – бягство на лъча",
        "5": "Дъждовни капки",
        "6": "Дъгов пръстен",
        "7": "Реакция – ударна вълна",
        "8": "Блещукащи звезди",
        "9": "Реакция – единичен клавиш",
        "10": "Змия",
        "11": "Prismo",
        "12": "Реакция – единичен клавиш 2",
        "13": "Синусоида",
        "15": "Радар",
        "16": "Издигаща се дъга",
        "17": "Разцъфващо цвете",
        "21": "Персонализиран (per-key)"
    })
}
