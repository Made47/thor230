import QtQuick

// Português (pt).
// Nowy język: skopiuj ten plik jako Lang_<kod>.qml (np. Lang_it.qml), zmień code, name
// i przetłumacz wartości. Klucze (lewa strona) to oryginalne teksty polskie - nie zmieniaj ich.
// Brakujące teksty zostaną pokazane po angielsku. Plik zostanie wykryty przy kompilacji.
QtObject {
    readonly property string code: "pt"
    readonly property string name: "Português"

    // tekst polski -> tłumaczenie
    readonly property var strings: ({
        "Thor 230 TKL Wireless – podświetlenie": "Thor 230 TKL Wireless – iluminação",
        "Efekt": "Efeito",
        "Własny (per-key)": "Personalizado (per-key)",
        "Informacje o urządzeniu": "Informações do dispositivo",
        "Ustawienia": "Definições",
        "Stan: nie odczytano": "Estado: não lido",
        "Natężenie": "Brilho",
        "Prędkość": "Velocidade",
        "Kolor": "Cor",
        "Wybierz kolor": "Escolher cor",
        "Wielokolorowy": "Multicolor",
        "Odczytaj z klawiatury": "Ler do teclado",
        "Zastosuj": "Aplicar",
        "Odśwież": "Atualizar",
        "Kolory innych efektów ustawione wcześniej w programie Genesis mogą wrócić do domyślnych przy pierwszej zmianie koloru z tego panelu.": "As cores de outros efeitos definidas anteriormente no programa Genesis podem voltar às predefinidas na primeira vez que alterar uma cor a partir deste painel.",
        "Lewy przycisk (także przeciąganie): maluj klawisze. Prawy przycisk: pobierz kolor z klawisza. „Zastosuj” wysyła kolory i włącza tryb Własny.": "Botão esquerdo (também arrastar): pintar teclas. Botão direito: obter a cor de uma tecla. «Aplicar» envia as cores e ativa o modo Personalizado.",
        "Pędzel": "Pincel",
        "Maluj grupę": "Pintar grupo",
        "Wyczyść": "Limpar",
        "Wczytaj…": "Carregar…",
        "Zapisz…": "Guardar…",
        "Wczytaj układ": "Carregar esquema",
        "Zapisz układ": "Guardar esquema",
        "Klawiatura (kabel USB)": "Teclado (cabo USB)",
        "Odbiornik 2.4 GHz (sterowanie nieobsługiwane)": "Recetor 2,4 GHz (controlo não suportado)",
        "Model": "Modelo",
        "Wersja firmware": "Versão do firmware",
        "Producent układu": "Fabricante do chip",
        "Oprogramowanie": "Software",
        "Wersja oprogramowania": "Versão do software",
        "Nie znaleziono klawiatury Thor 230 (ani odbiornika, ani kabla).": "Nenhum teclado Thor 230 encontrado (nem recetor, nem cabo).",
        "magistrala": "barramento",
        "urządzenie": "dispositivo",
        "odbiornik 2.4G": "recetor 2,4G",
        "Język aplikacji": "Idioma da aplicação",
        "Język": "Idioma",
        "Zmiana języka jest zapisywana i stosowana od razu.": "A alteração de idioma é guardada e aplicada de imediato.",
        "Błąd": "Erro",
        "Stan: ": "Estado: ",
        "natężenie": "brilho",
        "prędkość": "velocidade",
        "wielokolorowy": "multicolor",
        "jeden kolor": "uma cor",
        "Nie znaleziono klawiatury 331a:5023 na kablu USB (interfejs 1).\nPodłącz klawiaturę kablem - przez odbiornik 2.4 GHz sterowanie podświetleniem nie działa.": "Teclado 331a:5023 não encontrado no cabo USB (interface 1).\nLigue o teclado com o cabo – através do recetor 2,4 GHz o controlo da iluminação não funciona.",
        "Brak dostępu do {path}.\n\nDodaj regułę udev (raz):": "Sem acesso a {path}.\n\nAdicione uma regra udev (uma vez):",
        "Błąd komunikacji z klawiaturą:": "Erro de comunicação com o teclado:",
        "Nieprawidłowe kolory klawiszy": "Cores de teclas inválidas"
    })

    // numer efektu -> nazwa
    readonly property var effects: ({
        "0": "Desligado",
        "1": "Estático",
        "2": "Respiração",
        "3": "Néon",
        "4": "Reativo – fuga do feixe",
        "5": "Gotas de chuva",
        "6": "Anel arco-íris",
        "7": "Reativo – onda de choque",
        "8": "Estrelas cintilantes",
        "9": "Reativo – tecla única",
        "10": "Cobra",
        "11": "Prismo",
        "12": "Reativo – tecla única 2",
        "13": "Onda sinusoidal",
        "15": "Radar",
        "16": "Arco-íris ascendente",
        "17": "Flor a desabrochar",
        "21": "Personalizado (per-key)"
    })
}
