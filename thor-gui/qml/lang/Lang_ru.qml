import QtQuick

// Русский (ru).
// Nowy język: skopiuj ten plik jako Lang_<kod>.qml (np. Lang_it.qml), zmień code, name
// i przetłumacz wartości. Klucze (lewa strona) to oryginalne teksty polskie - nie zmieniaj ich.
// Brakujące teksty zostaną pokazane po angielsku. Plik zostanie wykryty przy kompilacji.
QtObject {
    readonly property string code: "ru"
    readonly property string name: "Русский"

    // tekst polski -> tłumaczenie
    readonly property var strings: ({
        "Thor 230 TKL Wireless – podświetlenie": "Thor 230 TKL Wireless – подсветка",
        "Efekt": "Эффект",
        "Własny (per-key)": "Пользовательский (per-key)",
        "Informacje o urządzeniu": "Информация об устройстве",
        "Ustawienia": "Настройки",
        "Stan: nie odczytano": "Состояние: не считано",
        "Natężenie": "Яркость",
        "Prędkość": "Скорость",
        "Kolor": "Цвет",
        "Wybierz kolor": "Выберите цвет",
        "Wielokolorowy": "Многоцветный",
        "Odczytaj z klawiatury": "Считать с клавиатуры",
        "Zastosuj": "Применить",
        "Odśwież": "Обновить",
        "Kolory innych efektów ustawione wcześniej w programie Genesis mogą wrócić do domyślnych przy pierwszej zmianie koloru z tego panelu.": "Цвета других эффектов, ранее заданные в программе Genesis, могут вернуться к значениям по умолчанию при первом изменении цвета из этой панели.",
        "Lewy przycisk (także przeciąganie): maluj klawisze. Prawy przycisk: pobierz kolor z klawisza. „Zastosuj” wysyła kolory i włącza tryb Własny.": "Левая кнопка (также перетаскивание): окрашивание клавиш. Правая кнопка: взять цвет с клавиши. «Применить» отправляет цвета и включает режим «Пользовательский».",
        "Pędzel": "Кисть",
        "Maluj grupę": "Окрасить группу",
        "Wyczyść": "Очистить",
        "Wczytaj…": "Загрузить…",
        "Zapisz…": "Сохранить…",
        "Wczytaj układ": "Загрузить раскладку",
        "Zapisz układ": "Сохранить раскладку",
        "Klawiatura (kabel USB)": "Клавиатура (USB-кабель)",
        "Odbiornik 2.4 GHz (sterowanie nieobsługiwane)": "Приёмник 2,4 ГГц (управление не поддерживается)",
        "Model": "Модель",
        "Wersja firmware": "Версия прошивки",
        "Producent układu": "Производитель чипа",
        "Oprogramowanie": "Программа",
        "Wersja oprogramowania": "Версия программы",
        "Nie znaleziono klawiatury Thor 230 (ani odbiornika, ani kabla).": "Клавиатура Thor 230 не найдена (ни приёмник, ни кабель).",
        "magistrala": "шина",
        "urządzenie": "устройство",
        "odbiornik 2.4G": "приёмник 2,4G",
        "Język aplikacji": "Язык приложения",
        "Język": "Язык",
        "Zmiana języka jest zapisywana i stosowana od razu.": "Изменение языка сохраняется и применяется сразу.",
        "Błąd": "Ошибка",
        "Stan: ": "Состояние: ",
        "natężenie": "яркость",
        "prędkość": "скорость",
        "wielokolorowy": "многоцветный",
        "jeden kolor": "один цвет",
        "Nie znaleziono klawiatury 331a:5023 na kablu USB (interfejs 1).\nPodłącz klawiaturę kablem - przez odbiornik 2.4 GHz sterowanie podświetleniem nie działa.": "Клавиатура 331a:5023 не найдена на USB-кабеле (интерфейс 1).\nПодключите клавиатуру кабелем – через приёмник 2,4 ГГц управление подсветкой не работает.",
        "Brak dostępu do {path}.\n\nDodaj regułę udev (raz):": "Нет доступа к {path}.\n\nДобавьте правило udev (один раз):",
        "Błąd komunikacji z klawiaturą:": "Ошибка связи с клавиатурой:",
        "Nieprawidłowe kolory klawiszy": "Неверные цвета клавиш"
    })

    // numer efektu -> nazwa
    readonly property var effects: ({
        "0": "Выкл.",
        "1": "Статичный",
        "2": "Дыхание",
        "3": "Неон",
        "4": "Реакция – побег луча",
        "5": "Капли дождя",
        "6": "Радужное кольцо",
        "7": "Реакция – ударная волна",
        "8": "Мерцающие звёзды",
        "9": "Реакция – одна клавиша",
        "10": "Змейка",
        "11": "Prismo",
        "12": "Реакция – одна клавиша 2",
        "13": "Синусоида",
        "15": "Радар",
        "16": "Восходящая радуга",
        "17": "Распускающийся цветок",
        "21": "Пользовательский (per-key)"
    })
}
