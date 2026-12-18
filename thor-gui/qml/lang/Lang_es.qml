import QtQuick

// Español (es).
// Nowy język: skopiuj ten plik jako Lang_<kod>.qml (np. Lang_it.qml), zmień code, name
// i przetłumacz wartości. Klucze (lewa strona) to oryginalne teksty polskie - nie zmieniaj ich.
// Brakujące teksty zostaną pokazane po angielsku. Plik zostanie wykryty przy kompilacji.
QtObject {
    readonly property string code: "es"
    readonly property string name: "Español"

    // tekst polski -> tłumaczenie
    readonly property var strings: ({
        "Thor 230 TKL Wireless – podświetlenie": "Thor 230 TKL Wireless – iluminación",
        "Efekt": "Efecto",
        "Własny (per-key)": "Personalizado (per-key)",
        "Informacje o urządzeniu": "Información del dispositivo",
        "Ustawienia": "Ajustes",
        "Stan: nie odczytano": "Estado: sin leer",
        "Natężenie": "Brillo",
        "Prędkość": "Velocidad",
        "Kolor": "Color",
        "Wybierz kolor": "Elegir color",
        "Wielokolorowy": "Multicolor",
        "Odczytaj z klawiatury": "Leer del teclado",
        "Zastosuj": "Aplicar",
        "Odśwież": "Actualizar",
        "Kolory innych efektów ustawione wcześniej w programie Genesis mogą wrócić do domyślnych przy pierwszej zmianie koloru z tego panelu.": "Los colores de otros efectos configurados antes en el programa Genesis pueden volver a los predeterminados la primera vez que cambies un color desde este panel.",
        "Lewy przycisk (także przeciąganie): maluj klawisze. Prawy przycisk: pobierz kolor z klawisza. „Zastosuj” wysyła kolory i włącza tryb Własny.": "Botón izquierdo (también arrastrar): pintar teclas. Botón derecho: tomar el color de una tecla. «Aplicar» envía los colores y activa el modo Personalizado.",
        "Pędzel": "Pincel",
        "Maluj grupę": "Pintar grupo",
        "Wyczyść": "Borrar",
        "Wczytaj…": "Cargar…",
        "Zapisz…": "Guardar…",
        "Wczytaj układ": "Cargar distribución",
        "Zapisz układ": "Guardar distribución",
        "Klawiatura (kabel USB)": "Teclado (cable USB)",
        "Odbiornik 2.4 GHz (sterowanie nieobsługiwane)": "Receptor de 2,4 GHz (control no compatible)",
        "Model": "Modelo",
        "Wersja firmware": "Versión del firmware",
        "Producent układu": "Fabricante del chip",
        "Oprogramowanie": "Software",
        "Wersja oprogramowania": "Versión del software",
        "Nie znaleziono klawiatury Thor 230 (ani odbiornika, ani kabla).": "No se encontró ningún teclado Thor 230 (ni receptor ni cable).",
        "magistrala": "bus",
        "urządzenie": "dispositivo",
        "odbiornik 2.4G": "receptor 2,4G",
        "Język aplikacji": "Idioma de la aplicación",
        "Język": "Idioma",
        "Zmiana języka jest zapisywana i stosowana od razu.": "El cambio de idioma se guarda y se aplica al instante.",
        "Błąd": "Error",
        "Stan: ": "Estado: ",
        "natężenie": "brillo",
        "prędkość": "velocidad",
        "wielokolorowy": "multicolor",
        "jeden kolor": "un solo color",
        "Nie znaleziono klawiatury 331a:5023 na kablu USB (interfejs 1).\nPodłącz klawiaturę kablem - przez odbiornik 2.4 GHz sterowanie podświetleniem nie działa.": "No se encontró el teclado 331a:5023 en el cable USB (interfaz 1).\nConecta el teclado con el cable – a través del receptor de 2,4 GHz el control de la iluminación no funciona.",
        "Brak dostępu do {path}.\n\nDodaj regułę udev (raz):": "Sin acceso a {path}.\n\nAñade una regla udev (una vez):",
        "Błąd komunikacji z klawiaturą:": "Error de comunicación con el teclado:",
        "Nieprawidłowe kolory klawiszy": "Colores de teclas no válidos"
    })

    // numer efektu -> nazwa
    readonly property var effects: ({
        "0": "Apagado",
        "1": "Estático",
        "2": "Respiración",
        "3": "Neón",
        "4": "Reactivo – fuga del haz",
        "5": "Gotas de lluvia",
        "6": "Anillo arcoíris",
        "7": "Reactivo – onda expansiva",
        "8": "Estrellas titilantes",
        "9": "Reactivo – tecla única",
        "10": "Serpiente",
        "11": "Prismo",
        "12": "Reactivo – tecla única 2",
        "13": "Onda sinusoidal",
        "15": "Radar",
        "16": "Arcoíris ascendente",
        "17": "Flor que florece",
        "21": "Personalizado (per-key)"
    })
}
