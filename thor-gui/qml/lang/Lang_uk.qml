import QtQuick

// Українська (uk).
// Nowy język: skopiuj ten plik jako Lang_<kod>.qml (np. Lang_it.qml), zmień code, name
// i przetłumacz wartości. Klucze (lewa strona) to oryginalne teksty polskie - nie zmieniaj ich.
// Brakujące teksty zostaną pokazane po angielsku. Plik zostanie wykryty przy kompilacji.
QtObject {
    readonly property string code: "uk"
    readonly property string name: "Українська"

    // tekst polski -> tłumaczenie
    readonly property var strings: ({
        "Thor 230 TKL Wireless – podświetlenie": "Thor 230 TKL Wireless – підсвічування",
        "Efekt": "Ефект",
        "Własny (per-key)": "Власний (per-key)",
        "Informacje o urządzeniu": "Інформація про пристрій",
        "Ustawienia": "Налаштування",
        "Stan: nie odczytano": "Стан: не зчитано",
        "Natężenie": "Яскравість",
        "Prędkość": "Швидкість",
        "Kolor": "Колір",
        "Wybierz kolor": "Виберіть колір",
        "Wielokolorowy": "Багатоколірний",
        "Odczytaj z klawiatury": "Зчитати з клавіатури",
        "Zastosuj": "Застосувати",
        "Odśwież": "Оновити",
        "Kolory innych efektów ustawione wcześniej w programie Genesis mogą wrócić do domyślnych przy pierwszej zmianie koloru z tego panelu.": "Кольори інших ефектів, раніше встановлені в програмі Genesis, можуть повернутися до типових під час першої зміни кольору з цієї панелі.",
        "Lewy przycisk (także przeciąganie): maluj klawisze. Prawy przycisk: pobierz kolor z klawisza. „Zastosuj” wysyła kolory i włącza tryb Własny.": "Ліва кнопка (також перетягування): фарбування клавіш. Права кнопка: взяти колір із клавіші. «Застосувати» надсилає кольори та вмикає режим «Власний».",
        "Pędzel": "Пензель",
        "Maluj grupę": "Зафарбувати групу",
        "Wyczyść": "Очистити",
        "Wczytaj…": "Завантажити…",
        "Zapisz…": "Зберегти…",
        "Wczytaj układ": "Завантажити розкладку",
        "Zapisz układ": "Зберегти розкладку",
        "Klawiatura (kabel USB)": "Клавіатура (USB-кабель)",
        "Odbiornik 2.4 GHz (sterowanie nieobsługiwane)": "Приймач 2,4 ГГц (керування не підтримується)",
        "Model": "Модель",
        "Wersja firmware": "Версія прошивки",
        "Producent układu": "Виробник чипа",
        "Oprogramowanie": "Програмне забезпечення",
        "Wersja oprogramowania": "Версія програми",
        "Nie znaleziono klawiatury Thor 230 (ani odbiornika, ani kabla).": "Клавіатуру Thor 230 не знайдено (ні приймача, ні кабелю).",
        "magistrala": "шина",
        "urządzenie": "пристрій",
        "odbiornik 2.4G": "приймач 2,4G",
        "Język aplikacji": "Мова програми",
        "Język": "Мова",
        "Zmiana języka jest zapisywana i stosowana od razu.": "Зміна мови зберігається та застосовується одразу.",
        "Błąd": "Помилка",
        "Stan: ": "Стан: ",
        "natężenie": "яскравість",
        "prędkość": "швидкість",
        "wielokolorowy": "багатоколірний",
        "jeden kolor": "один колір",
        "Nie znaleziono klawiatury 331a:5023 na kablu USB (interfejs 1).\nPodłącz klawiaturę kablem - przez odbiornik 2.4 GHz sterowanie podświetleniem nie działa.": "Клавіатуру 331a:5023 не знайдено на USB-кабелі (інтерфейс 1).\nПідключіть клавіатуру кабелем – через приймач 2,4 ГГц керування підсвічуванням не працює.",
        "Brak dostępu do {path}.\n\nDodaj regułę udev (raz):": "Немає доступу до {path}.\n\nДодайте правило udev (один раз):",
        "Błąd komunikacji z klawiaturą:": "Помилка зв'язку з клавіатурою:",
        "Nieprawidłowe kolory klawiszy": "Неправильні кольори клавіш"
    })

    // numer efektu -> nazwa
    readonly property var effects: ({
        "0": "Вимкнено",
        "1": "Статичний",
        "2": "Дихання",
        "3": "Неон",
        "4": "Реакція – втеча променя",
        "5": "Краплі дощу",
        "6": "Райдужне кільце",
        "7": "Реакція – ударна хвиля",
        "8": "Мерехтливі зірки",
        "9": "Реакція – одна клавіша",
        "10": "Змійка",
        "11": "Prismo",
        "12": "Реакція – одна клавіша 2",
        "13": "Синусоїда",
        "15": "Радар",
        "16": "Висхідна веселка",
        "17": "Квітка, що розквітає",
        "21": "Власний (per-key)"
    })
}
