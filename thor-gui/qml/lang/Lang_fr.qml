import QtQuick

// Français (fr).
// Nowy język: skopiuj ten plik jako Lang_<kod>.qml (np. Lang_it.qml), zmień code, name
// i przetłumacz wartości. Klucze (lewa strona) to oryginalne teksty polskie - nie zmieniaj ich.
// Brakujące teksty zostaną pokazane po angielsku. Plik zostanie wykryty przy kompilacji.
QtObject {
    readonly property string code: "fr"
    readonly property string name: "Français"

    // tekst polski -> tłumaczenie
    readonly property var strings: ({
        "Thor 230 TKL Wireless – podświetlenie": "Thor 230 TKL Wireless – rétroéclairage",
        "Efekt": "Effet",
        "Własny (per-key)": "Personnalisé (par touche)",
        "Informacje o urządzeniu": "Informations sur l'appareil",
        "Ustawienia": "Paramètres",
        "Stan: nie odczytano": "État : non lu",
        "Natężenie": "Luminosité",
        "Prędkość": "Vitesse",
        "Kolor": "Couleur",
        "Wybierz kolor": "Choisir une couleur",
        "Wielokolorowy": "Multicolore",
        "Odczytaj z klawiatury": "Lire depuis le clavier",
        "Zastosuj": "Appliquer",
        "Odśwież": "Actualiser",
        "Kolory innych efektów ustawione wcześniej w programie Genesis mogą wrócić do domyślnych przy pierwszej zmianie koloru z tego panelu.": "Les couleurs des autres effets définies auparavant dans le logiciel Genesis peuvent revenir aux valeurs par défaut lors du premier changement de couleur depuis ce panneau.",
        "Lewy przycisk (także przeciąganie): maluj klawisze. Prawy przycisk: pobierz kolor z klawisza. „Zastosuj” wysyła kolory i włącza tryb Własny.": "Bouton gauche (glisser aussi) : peindre les touches. Bouton droit : prendre la couleur d'une touche. « Appliquer » envoie les couleurs et active le mode Personnalisé.",
        "Pędzel": "Pinceau",
        "Maluj grupę": "Peindre le groupe",
        "Wyczyść": "Effacer",
        "Wczytaj…": "Charger…",
        "Zapisz…": "Enregistrer…",
        "Wczytaj układ": "Charger une disposition",
        "Zapisz układ": "Enregistrer la disposition",
        "Klawiatura (kabel USB)": "Clavier (câble USB)",
        "Odbiornik 2.4 GHz (sterowanie nieobsługiwane)": "Récepteur 2,4 GHz (contrôle non pris en charge)",
        "Model": "Modèle",
        "Wersja firmware": "Version du firmware",
        "Producent układu": "Fabricant de la puce",
        "Oprogramowanie": "Logiciel",
        "Wersja oprogramowania": "Version du logiciel",
        "Nie znaleziono klawiatury Thor 230 (ani odbiornika, ani kabla).": "Aucun clavier Thor 230 trouvé (ni récepteur, ni câble).",
        "magistrala": "bus",
        "urządzenie": "périphérique",
        "odbiornik 2.4G": "récepteur 2,4G",
        "Język aplikacji": "Langue de l'application",
        "Język": "Langue",
        "Zmiana języka jest zapisywana i stosowana od razu.": "Le changement de langue est enregistré et appliqué immédiatement.",
        "Błąd": "Erreur",
        "Stan: ": "État : ",
        "natężenie": "luminosité",
        "prędkość": "vitesse",
        "wielokolorowy": "multicolore",
        "jeden kolor": "une seule couleur",
        "Nie znaleziono klawiatury 331a:5023 na kablu USB (interfejs 1).\nPodłącz klawiaturę kablem - przez odbiornik 2.4 GHz sterowanie podświetleniem nie działa.": "Clavier 331a:5023 introuvable sur le câble USB (interface 1).\nBranchez le clavier avec le câble – via le récepteur 2,4 GHz, le contrôle du rétroéclairage ne fonctionne pas.",
        "Brak dostępu do {path}.\n\nDodaj regułę udev (raz):": "Pas d'accès à {path}.\n\nAjoutez une règle udev (une seule fois) :",
        "Błąd komunikacji z klawiaturą:": "Erreur de communication avec le clavier :",
        "Nieprawidłowe kolory klawiszy": "Couleurs de touches invalides"
    })

    // numer efektu -> nazwa
    readonly property var effects: ({
        "0": "Éteint",
        "1": "Statique",
        "2": "Respiration",
        "3": "Néon",
        "4": "Réactif – fuite du faisceau",
        "5": "Gouttes de pluie",
        "6": "Anneau arc-en-ciel",
        "7": "Réactif – onde de choc",
        "8": "Étoiles scintillantes",
        "9": "Réactif – touche unique",
        "10": "Serpent",
        "11": "Prismo",
        "12": "Réactif – touche unique 2",
        "13": "Onde sinusoïdale",
        "15": "Radar",
        "16": "Arc-en-ciel montant",
        "17": "Fleur qui éclot",
        "21": "Personnalisé (par touche)"
    })
}
