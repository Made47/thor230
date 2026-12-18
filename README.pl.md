# Thor 230 – podświetlenie klawiatury Genesis Thor 230 TKL Wireless

*[English version](README.md)*

Nieoficjalny, otwarty program do zmiany podświetlenia RGB klawiatury **Genesis Thor 230 TKL Wireless**
na **Linuksie, Windowsie i macOS**. Genesis udostępnia program tylko na Windows. Ten działa wszędzie
i ma wersję z oknem (GUI) oraz z wiersza poleceń (`thorctl`).

> Projekt nie jest powiązany z firmą Genesis / Natec. Protokół ustalono, nagrywając komunikację
> oryginalnego programu z klawiaturą. Program wysyła wyłącznie te same polecenia, które wysyła
> oryginał, i przed każdą zmianą zapisuje kopię ustawień klawiatury. Mimo to używasz go na własną
> odpowiedzialność.

> **Stworzone z pomocą AI:** ta aplikacja (kod, analiza protokołu i dokumentacja) powstała przy
> pomocy sztucznej inteligencji (Claude od Anthropic), a autor ją sprawdził i przetestował.

## Co potrafi

- **16 efektów** podświetlenia (Statyczny, Oddychający, Neonowy, Fala sinusoidalna, Wąż, Radar…)
  z regulacją jasności, szybkości i koloru (jeden kolor albo tęcza)
- **Tryb Własny**: osobny kolor dla każdego klawisza, wybór klawiszy myszką na rysunku klawiatury,
  gotowe grupy (WASD, strzałki, F1–F12, cyfry…), zapisywanie i wczytywanie układów
- **Informacje o urządzeniu**: model, wersja firmware, sposób podłączenia
- **15 języków**: polski, angielski, czeski, słowacki, ukraiński, rosyjski, rumuński, węgierski,
  litewski, bułgarski, niderlandzki, portugalski, niemiecki, francuski i hiszpański
  (domyślnie język systemu)

## Ważne: klawiatura musi być podłączona kablem USB

Program steruje klawiaturą tylko wtedy, gdy jest podłączona **kablem USB**.
Przez odbiornik 2,4 GHz klawiatura używa innego protokołu, który nie jest obsługiwany.

| Jak podłączona | Identyfikator USB | Obsługa |
|---|---|---|
| Kabel USB | `331a:5023` | tak |
| Odbiornik 2,4 GHz | `3554:fa09` | nie (widoczny tylko w zakładce Informacje) |

---

## Pobieranie gotowego programu

Gotowe pliki są w zakładce **[Releases](../../releases/latest)** (po prawej stronie strony projektu).

| System | Komputery z Intel / AMD (x86-64) | Komputery ARM64 |
|---|---|---|
| Linux | `thor230-linux-x86_64.tar.gz` | `thor230-linux-aarch64.tar.gz` |
| Windows 10 / 11 | `thor230-windows-x86_64.zip` | `thor230-windows-arm64.zip` (eksperymentalnie) |
| macOS 12 lub nowszy | `thor230-macos-x86_64.dmg` (Intel) | `thor230-macos-arm64.dmg` (Apple M1/M2/M3/M4) |

### Windows

1. Rozpakuj plik `.zip` w dowolnym miejscu.
2. Uruchom `thor-gui.exe`.
3. Program nie jest podpisany certyfikatem, więc Windows może pokazać ostrzeżenie SmartScreen:
   kliknij **Więcej informacji → Uruchom mimo to**.
4. Jeśli pojawi się błąd o brakującym `VCRUNTIME140.dll`, zainstaluj
   [Microsoft Visual C++ Redistributable](https://aka.ms/vc14/vc_redist.x64.exe)
   (na komputerach ARM64: [wersja ARM64](https://aka.ms/vc14/vc_redist.arm64.exe)).

Zamknij oryginalny program Genesis, jeśli działa – oba naraz mogą sobie przeszkadzać.

### macOS

1. Otwórz plik `.dmg` i przeciągnij **Thor 230** do folderu **Aplikacje**.
2. Aplikacja nie jest podpisana przez Apple, więc za pierwszym razem kliknij ją
   **prawym przyciskiem → Otwórz → Otwórz**. Jeśli to nie pomaga, w Terminalu:
   ```bash
   xattr -dr com.apple.quarantine "/Applications/Thor 230.app"
   ```
3. Jeśli program nie widzi klawiatury, zezwól mu na dostęp w
   **Ustawienia systemowe → Prywatność i ochrona → Monitorowanie wprowadzania**.

Program w wierszu poleceń jest w środku aplikacji: `/Applications/Thor 230.app/Contents/MacOS/thorctl`.

### Linux

Gotowa paczka potrzebuje biblioteki Qt 6 z Twojej dystrybucji:

| Dystrybucja | Polecenie |
|---|---|
| Fedora | `sudo dnf install qt6-qtbase qt6-qtdeclarative` |
| Ubuntu 24.04+ / Debian 12+ | `sudo apt install qml6-module-qtquick-controls qml6-module-qtquick-layouts qml6-module-qtquick-dialogs qml6-module-qtquick-window qml6-module-qtquick-templates qml6-module-qtqml-workerscript` |
| Arch / Manjaro / EndeavourOS | `sudo pacman -S qt6-base qt6-declarative` |

Potem:
```bash
tar xzf thor230-linux-x86_64.tar.gz
cd thor230-linux-x86_64
./install.sh
```

`install.sh` kopiuje programy do `~/.local/bin`, dodaje skrót **„Thor 230 – podświetlenie”**
do menu aplikacji i (raz, po podaniu hasła `sudo`) instaluje regułę udev. Dzięki tej regule
program działa jako zwykły użytkownik, bez `sudo`. **Po instalacji odłącz i podłącz ponownie
kabel klawiatury.**

Jeśli paczka nie uruchamia się na Twojej dystrybucji, skompiluj program sam (niżej) – to kilka poleceń.

---

## Kompilacja ze źródeł

Potrzebne są: **Rust 1.82 lub nowszy**, **Qt 6** (moduły Base i Declarative/QML) oraz kompilator C++.
Pierwsza kompilacja trwa kilka minut, bo budowane są też wiązania Rust ↔ Qt
([cxx-qt](https://github.com/KDAB/cxx-qt)). Kolejne są szybkie.

Pobranie kodu:
```bash
git clone https://github.com/Made47/thor230.git
cd thor230
```
(albo pobierz ZIP przyciskiem **Code → Download ZIP** i rozpakuj)

### Fedora

```bash
sudo dnf install cargo rust gcc-c++ qt6-qtbase-devel qt6-qtdeclarative-devel
./install.sh
```

### Ubuntu 24.04+ / Debian 12+ / Linux Mint 22+ / Pop!_OS

Rust z repozytoriów Ubuntu i Debiana jest zwykle za stary, więc instalujemy go przez
[rustup](https://rustup.rs) (oficjalny instalator Rusta, działa bez `sudo`):

```bash
sudo apt update
sudo apt install build-essential curl pkg-config libgl-dev \
    qt6-base-dev qt6-base-dev-tools qt6-declarative-dev qmake6 \
    qml6-module-qtquick qml6-module-qtquick-controls qml6-module-qtquick-dialogs \
    qml6-module-qtquick-layouts qml6-module-qtquick-window qml6-module-qtquick-templates \
    qml6-module-qtqml-workerscript
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
./install.sh
```

### Arch Linux / Manjaro / EndeavourOS

```bash
sudo pacman -S --needed base-devel rust qt6-base qt6-declarative
./install.sh
```

### Inne dystrybucje Linuksa

Zainstaluj Rust (najlepiej przez [rustup](https://rustup.rs)), kompilator C++ oraz pakiety
deweloperskie Qt 6 Base i Qt 6 Declarative, potem uruchom `./install.sh`.
Jeśli kompilacja zgłasza, że nie znajduje Qt, wskaż program `qmake` z Qt 6, np.:
```bash
export QMAKE=/usr/lib64/qt6/bin/qmake     # Fedora/openSUSE
export QMAKE=/usr/lib/qt6/bin/qmake       # Debian/Ubuntu/Arch
```

### Bez instalowania (tylko kompilacja)

```bash
cargo build --release
./target/release/thor-gui          # okno
./target/release/thorctl info      # wiersz poleceń
```
Bez reguły udev (instaluje ją `install.sh`, plik `dist/70-thor230.rules`) dostęp do klawiatury
ma tylko `root`.

### Windows

1. Zainstaluj [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
   (składnik *Programowanie aplikacji klasycznych w języku C++*).
2. Zainstaluj [Rust](https://rustup.rs).
3. Zainstaluj Qt 6.8 instalatorem online z [qt.io](https://www.qt.io/download-qt-installer-oss),
   wariant **MSVC 2022 64-bit**.
4. W terminalu (ścieżkę dopasuj do swojej instalacji Qt):
   ```powershell
   $env:PATH = "C:\Qt\6.8.3\msvc2022_64\bin;$env:PATH"
   cargo build --release
   windeployqt --qmldir thor-gui/qml target/release/thor-gui.exe
   ```

### macOS

```bash
xcode-select --install
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
brew install qt
cargo build --release
```

---

## Używanie

### Okno (GUI)

Uruchom **Thor 230 – podświetlenie** z menu aplikacji (Linux), `thor-gui.exe` (Windows)
albo **Thor 230** z Aplikacji (macOS). Zakładki:

- **Efekt** – wybór efektu, jasności, szybkości i koloru, przycisk *Zastosuj*
- **Własny (per-key)** – zaznacz klawisze na rysunku, wybierz kolor, *Zastosuj*
- **Informacje o urządzeniu** – model, wersja firmware, połączenie
- **Ustawienia** – język programu

### Wiersz poleceń (`thorctl`)

```text
thorctl info                             model, wersja firmware, wersja programu
thorctl status                           aktualny efekt i ustawienia
thorctl effects                          lista efektów
thorctl effect NAZWA|NR [--brightness 0-4] [--speed 0-4] [--color RRGGBB | --multicolor]
thorctl perkey fill RRGGBB               wszystkie klawisze na jeden kolor
thorctl perkey set A=ff0000 wasd=00ff00  wybrane klawisze lub grupy
thorctl keys                             nazwy klawiszy i grup
thorctl restore PLIK                     przywróć ustawienia z kopii
thorctl map                              (tylko Linux, dla programistów) mapowanie klawiszy
--dry-run                                pokaż, co zostałoby wysłane, nic nie zmieniaj
```

Przykłady:
```bash
thorctl effect statyczny --color 00ff00 --brightness 4     # zielone podświetlenie
thorctl effect oddychajacy --multicolor --speed 2          # oddychanie w kolorach tęczy
thorctl perkey set all=000000 wasd=ff0000 arrows=0000ff    # tylko WASD na czerwono i strzałki na niebiesko
thorctl effect off                                         # wyłącz podświetlenie
```
Nazwy efektów można pisać bez polskich znaków, skracać (`odd`, `waz`) lub podawać po angielsku.

---

## Rozwiązywanie problemów

**„Nie znaleziono klawiatury”**
Sprawdź, czy klawiatura jest podłączona **kablem USB**, a nie tylko odbiornikiem.
Na Linuksie: `lsusb | grep 331a` powinno pokazać `331a:5023`.

**„Brak dostępu” (Linux)**
Reguła udev nie jest zainstalowana albo nie zadziałała. Uruchom `./install.sh`
albo ręcznie:
```bash
sudo cp dist/70-thor230.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
```
i podłącz kabel klawiatury ponownie. Nie uruchamiaj okna przez `sudo`.

**Podświetlenie zmieniło się na coś dziwnego**
Przed każdą zmianą program zapisuje kopię ustawień klawiatury (`backup-*.bin`, patrz niżej).
Przywrócisz ją poleceniem `thorctl restore ŚCIEŻKA/backup-….bin`.

**Coś nie działa na Twoim systemie**
Zgłoś problem w zakładce **Issues**: podaj system, wersję programu (`thorctl --version`)
i wynik `thorctl info`.

---

## Gdzie program zapisuje dane

| System | Katalog |
|---|---|
| Linux | `~/.config/thorctl/` |
| Windows | `%APPDATA%\thorctl\` |
| macOS | `~/Library/Application Support/thorctl/` |

Pliki: `backup-*.bin` – kopie ustawień klawiatury sprzed każdej zmiany, `colors_0a.bin` – kolory
efektów, `perkey.json` – ostatni układ Własny, `gui.json` – wybrany język.

---

## Dla programistów

### Budowa projektu

| Katalog | Zawartość |
|---|---|
| `thor-core` | biblioteka: protokół USB, efekty, kolory, mapa klawiszy, informacje o urządzeniu |
| `thorctl` | program w wierszu poleceń |
| `thor-gui` | okno w Qt 6 / QML przez [cxx-qt](https://github.com/KDAB/cxx-qt) |
| `dist`, `packaging` | reguła udev, skrót do menu, pliki do paczek Linux/macOS |
| `.github/workflows/build.yml` | automatyczne budowanie paczek dla 6 platform |

Dostęp do klawiatury: na Linuksie przez `hidraw` (bez dodatkowych bibliotek),
na Windows i macOS przez [hidapi](https://crates.io/crates/hidapi).

### Testy

```bash
cargo test -p thor-core
```
Testy porównują bajt po bajcie ramki generowane przez program z ramkami nagranymi
z oryginalnego programu Genesis (przełączanie 19 efektów, kolor, tryb wielokolorowy, kolory klawiszy).

### Dodanie nowego języka

Każdy język to osobny plik `thor-gui/qml/lang/Lang_<kod>.qml`.

1. Skopiuj `Lang_en.qml` jako np. `Lang_it.qml`.
2. Zmień `code` (`"it"`) i `name` (nazwa języka w tym języku, np. `"Italiano"`).
3. Przetłumacz **wartości** w `strings` i `effects`. Klucze po lewej stronie (polskie teksty)
   zostaw bez zmian.
4. `cargo build --release` – język zostanie wykryty automatycznie, bez zmian w kodzie.

Brakujące tłumaczenia są pokazywane po angielsku.

### Wydawanie nowej wersji

Zmień `version` w głównym `Cargo.toml`, a potem:
```bash
git commit -am "Wersja 1.0.1"
git tag v1.0.1
git push && git push --tags
```
GitHub Actions zbuduje paczki dla wszystkich systemów i doda je do zakładki Releases.

### Wygląd okna

Domyślnie używany jest styl Fusion (dopasowuje się do jasnego i ciemnego motywu systemu).
W KDE Plasma z pakietem `qqc2-desktop-style` możesz użyć stylu KDE:
`QT_QUICK_CONTROLS_STYLE=org.kde.desktop thor-gui`.

## Licencja

[MIT](LICENSE) – możesz swobodnie używać, zmieniać i rozpowszechniać program.
