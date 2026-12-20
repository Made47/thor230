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
- **Tryb Własny**: osobny kolor dla każdego klawisza, malowanie myszką na rysunku klawiatury –
  pędzel, prostokąt, gradient i zamiana koloru, cofnij/ponów (Ctrl+Z / Ctrl+Y), gotowe grupy
  (WASD, strzałki, F1–F12, cyfry…), zapisywanie i wczytywanie układów
- **Przemapowanie klawiszy i makra**: każdy klawisz może stać się innym klawiszem, skrótem (Ctrl+C…),
  klawiszem multimedialnym, przyciskiem myszy, makrem (nagrywanym w programie, z powtórzeniami) albo
  zostać wyłączony – zapisuje się w klawiaturze
- **Ustawienia klawiatury**: czas uśpienia w trybie bezprzewodowym, debounce, podwójny klawisz (filtr dublowania), przywracanie ustawień fabrycznych
- **Profile**: zapisz bieżące podświetlenie pod nazwą i przełączaj jednym kliknięciem – w oknie,
  z ikony w zasobniku albo poleceniem `thorctl profile apply NAZWA`
- **Zasobnik systemowy i autostart**: program może działać w zasobniku, uruchamiać się razem
  z systemem i stosować wybrany profil po każdym podłączeniu klawiatury
- **Sprawdzanie aktualizacji**: informacja o nowej wersji opublikowanej na GitHubie (można wyłączyć)
- **Wyjście JSON** w `thorctl` (`--json`) – do skryptów, pasków stanu i automatyki domowej
- **OpenRGB**: w zestawie natywny kontroler dla [OpenRGB](openrgb/README.md)
- **Informacje o urządzeniu**: model, wersja firmware, sposób podłączenia
- **15 języków**: polski, angielski, czeski, słowacki, ukraiński, rosyjski, rumuński, węgierski,
  litewski, bułgarski, niderlandzki, portugalski, niemiecki, francuski i hiszpański
  (domyślnie język systemu)

## Połączenie: kabel USB albo odbiornik 2,4 GHz

| Jak podłączona | Identyfikator USB | Co działa |
|---|---|---|
| Kabel USB | `331a:5023` | wszystko |
| Odbiornik 2,4 GHz | `3554:fa09` | podświetlenie (efekty, kolory, tryb Własny), profile, uśpienie, debounce, podwójny klawisz |

Przemapowanie klawiszy, makra i *Przywróć ustawienia fabryczne* wymagają na razie kabla (nagrania
programu Genesis przez odbiornik obejmują tylko podświetlenie). Gdy podłączone są oba, używany jest
kabel. Przez odbiornik klawiatura musi być obudzona – jeśli nie odpowiada, naciśnij dowolny klawisz.
Poziom baterii pokazuje tylko sama klawiatura (Fn+Enter podświetla klawisze 1–9), więc program go nie
wyświetla.

---

## Pobieranie gotowego programu

Gotowe pliki są w zakładce **[Releases](../../releases/latest)** (po prawej stronie strony projektu).

| System | Komputery z Intel / AMD (x86-64) | Komputery ARM64 |
|---|---|---|
| Linux – Ubuntu 24.04+, Debian 13+, Mint 22+ | `thor230-linux-x86_64.deb` | `thor230-linux-aarch64.deb` |
| Linux – Arch, Manjaro, EndeavourOS | `thor230-linux-x86_64.PKGBUILD` (+ `-pacman.tar.gz`) | `thor230-linux-aarch64.PKGBUILD` |
| Linux – dowolna dystrybucja | `thor230-linux-x86_64.AppImage` albo `.tar.gz` | `thor230-linux-aarch64.AppImage` albo `.tar.gz` |
| Windows 10 / 11 | `thor230-windows-x86_64-setup.exe` (instalator) albo `.zip` | `thor230-windows-arm64-setup.exe` albo `.zip` (eksperymentalnie) |
| macOS 12 lub nowszy | `thor230-macos-x86_64.dmg` (Intel) albo `.app.zip` | `thor230-macos-arm64.dmg` (Apple M1/M2/M3/M4) albo `.app.zip` |

Wszystkie paczki buduje GitHub Actions za pomocą
[cargo-packager](https://github.com/crabnebula-dev/cargo-packager).

### Windows

**Instalator (zalecany):** uruchom `thor230-windows-x86_64-setup.exe`.

- Instaluje program dla bieżącego użytkownika (bez uprawnień administratora)
  w `%LOCALAPPDATA%\Programs\Thor 230` – katalog można zmienić.
- Na stronie **Dodatkowe opcje**: uruchamianie razem z Windows (w zasobniku) i **dodanie `thorctl`
  do `PATH`** (potem otwórz nowe okno terminala); na ostatniej stronie: skrót na pulpicie.
- Wersja zainstalowana starym instalatorem (do 1.2.0) jest najpierw usuwana automatycznie.
- Instalacja bez okien: `thor230-windows-x86_64-setup.exe /S` – z `/AUTOSTART` i/lub `/ADDTOPATH`
  dla opcji powyżej.
- Jeśli w systemie brakuje Microsoft Visual C++ Runtime, instalator go doinstaluje
  (Windows zapyta o zgodę).
- Instalacja nowszej wersji na starą to aktualizacja – ustawienia i profile zostają.
- Odinstalowanie jak każdego programu: **Ustawienia → Aplikacje**; ustawienia w `%APPDATA%\thorctl`
  zostają na dysku, chyba że w deinstalatorze zaznaczysz **Usuń ustawienia i profile programu**.
- Instalator ma 15 języków i sam wybiera język Windows.

**Bez instalacji:** rozpakuj plik `.zip` w dowolnym miejscu i uruchom `thor-gui.exe`. Jeśli pojawi się
błąd o brakującym `VCRUNTIME140.dll`, zainstaluj
[Microsoft Visual C++ Redistributable](https://aka.ms/vc14/vc_redist.x64.exe)
(na komputerach ARM64: [wersja ARM64](https://aka.ms/vc14/vc_redist.arm64.exe)).

Program nie jest podpisany certyfikatem, więc Windows może pokazać ostrzeżenie SmartScreen:
kliknij **Więcej informacji → Uruchom mimo to**.

Zamknij oryginalny program Genesis, jeśli działa – oba naraz mogą sobie przeszkadzać.

### macOS

1. Otwórz plik `.dmg` i przeciągnij **Thor 230** do folderu **Aplikacje**
   (albo rozpakuj `thor230-macos-*.app.zip` i przenieś tam **Thor 230.app** samodzielnie).
2. Aplikacja nie jest podpisana przez Apple, więc za pierwszym razem kliknij ją
   **prawym przyciskiem → Otwórz → Otwórz**. Jeśli to nie pomaga, w Terminalu:
   ```bash
   xattr -dr com.apple.quarantine "/Applications/Thor 230.app"
   ```
3. Jeśli program nie widzi klawiatury, zezwól mu na dostęp w
   **Ustawienia systemowe → Prywatność i ochrona → Monitorowanie wprowadzania**.

Program w wierszu poleceń jest w środku aplikacji: `/Applications/Thor 230.app/Contents/MacOS/thorctl`.

### Linux

**Ubuntu / Debian / Linux Mint (`.deb`)** – Qt doinstaluje się samo jako zależność:
```bash
sudo apt install ./thor230-linux-x86_64.deb
```

**Arch / Manjaro / EndeavourOS (pacman)** – pobierz plik `.PKGBUILD` (archiwum `-pacman.tar.gz`
`makepkg` pobierze sam, możesz też położyć je obok):
```bash
mkdir thor230 && cd thor230
mv ~/Pobrane/thor230-linux-x86_64.PKGBUILD PKGBUILD
makepkg -si
```

Paczki `.deb` i pacman instalują `thor-gui` i `thorctl` w `/usr/bin`, skrót do menu i regułę udev.
**Po instalacji odłącz i podłącz ponownie kabel klawiatury.**

**AppImage (dowolna dystrybucja, Qt w środku):**
```bash
chmod +x thor230-linux-x86_64.AppImage
./thor230-linux-x86_64.AppImage
```
AppImage nie zainstaluje reguły udev – bez niej klawiatura działa tylko z `sudo`. Zainstaluj ją raz
(okno programu pokazuje to polecenie, gdy nie ma dostępu do klawiatury):
```bash
printf '%s\n' 'KERNEL=="hidraw*", ATTRS{idVendor}=="331a", ATTRS{idProduct}=="5023", TAG+="uaccess"' \
  'KERNEL=="hidraw*", ATTRS{idVendor}=="3554", ATTRS{idProduct}=="fa09", TAG+="uaccess"' \
  | sudo tee /etc/udev/rules.d/70-thor230.rules
sudo udevadm control --reload-rules && sudo udevadm trigger
```

**`.tar.gz` z `install.sh` (np. Fedora)** – potrzebuje biblioteki Qt 6 z Twojej dystrybucji:

| Dystrybucja | Polecenie |
|---|---|
| Fedora | `sudo dnf install qt6-qtbase qt6-qtdeclarative` |
| Ubuntu 24.04+ / Debian 12+ | `sudo apt install qml6-module-qtquick-controls qml6-module-qtquick-layouts qml6-module-qtquick-dialogs qml6-module-qtquick-window qml6-module-qtquick-templates qml6-module-qtqml-workerscript libqt6widgets6 libqt6network6` |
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
- **Własny (per-key)** – pomaluj klawisze i kliknij *Zastosuj*. Narzędzia:
  - *Pędzel* – kliknij lub przeciągnij po klawiszach
  - *Prostokąt* – przeciągnij prostokąt, klawisze w środku dostaną kolor pędzla
  - *Gradient* – przeciągnij linię, klawisze dostaną przejście od koloru pędzla do *Koloru 2*
  - *Zamień kolor* – kliknij klawisz, jego kolor zmieni się na kolor pędzla na całej klawiaturze
  - prawy przycisk pobiera kolor z klawisza; *Cofnij* / *Ponów* (Ctrl+Z / Ctrl+Y)
- **Klawisze** – kliknij klawisz na rysunku i wybierz, co ma robić: *Domyślna*, *Inny klawisz / skrót*
  (z Ctrl/Shift/Alt/Win), *Multimedia*, *Przycisk myszy*, *Makro* (z powtórzeniami), *Fn* albo
  *Wyłączony*. Edytor makra nagrywa to, co piszesz (razem z przerwami), albo przyjmuje sekwencję
  tekstem. *Zastosuj* wysyła cały układ do klawiatury, która go pamięta – także na innych komputerach.
- **Profile** – *Zapisz bieżący jako…* zapamiętuje to, co klawiatura pokazuje teraz (efekt z jego
  ustawieniami albo kolory wszystkich klawiszy w trybie Własnym); dwuklik lub *Zastosuj* przełącza,
  można też zmieniać nazwy i usuwać profile
- **Informacje o urządzeniu** – model, wersja firmware, połączenie; ustawienia klawiatury: uśpienie
  w trybie bezprzewodowym (wyłączone, 30 s – 20 min), debounce (Stage 1–5), podwójny klawisz (wyłączony
  albo 10–127 ms: ponowne wciśnięcie tego samego klawisza w tym czasie jest ignorowane)
  i *Przywróć ustawienia fabryczne…*
- **Ustawienia** – język, zasobnik systemowy, autostart, profil stosowany po podłączeniu klawiatury,
  sprawdzanie aktualizacji

#### Zasobnik systemowy i autostart

Gdy ikona w zasobniku jest włączona (domyślnie), zamknięcie okna nie kończy programu – działa on dalej
w zasobniku. Kliknięcie ikony otwiera okno, a jej menu zawiera profile, *Wyłącz podświetlenie*
i *Zakończ*. *Uruchamiaj razem z systemem* dodaje program do autostartu (startuje schowany w zasobniku):

| System | Wpis autostartu |
|---|---|
| Linux | `~/.config/autostart/thor-gui.desktop` (KDE, GNOME, XFCE…) |
| Windows | wartość `Thor230` w `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` |
| macOS | `~/Library/LaunchAgents/pl.thor230.gui.plist` |

Schowany w zasobniku program uruchomisz też sam: `thor-gui --minimized`. Ponowne uruchomienie
programu tylko pokazuje okno już działającej kopii. W GNOME ikona w zasobniku wymaga rozszerzenia
*AppIndicator* (Ubuntu ma je domyślnie, w Fedorze z GNOME trzeba je doinstalować). KDE Plasma
obsługuje zasobnik od razu.

*Po podłączeniu klawiatury zastosuj profil* przywraca wybrany profil (albo ostatnio używany) przy
każdym podłączeniu klawiatury kablem – i przy starcie programu, jeśli klawiatura jest już podłączona.

#### Sprawdzanie aktualizacji

Najwyżej raz dziennie program pyta API GitHuba o numer najnowszego wydania
(`api.github.com/repos/Made47/thor230/releases/latest`) i gdy jest nowsza wersja, pokazuje pasek
z przyciskiem *Pobierz*. Nic więcej nie jest wysyłane. Wyłączysz to w *Ustawienia → Aktualizacje*.

### Wiersz poleceń (`thorctl`)

```text
thorctl info                             model, wersja firmware, wersja programu
thorctl status                           aktualny efekt i ustawienia
thorctl effects                          lista efektów
thorctl effect NAZWA|NR [--brightness 0-4] [--speed 0-4] [--color RRGGBB | --multicolor]
thorctl perkey fill RRGGBB               wszystkie klawisze na jeden kolor
thorctl perkey set A=ff0000 wasd=00ff00  wybrane klawisze lub grupy
thorctl keys                             nazwy klawiszy i grup
thorctl profile list                     zapisane profile (* = ostatnio użyty)
thorctl profile show NAZWA               ustawienia profilu
thorctl profile save NAZWA               zapisz bieżący stan klawiatury jako profil
thorctl profile apply NAZWA              wyślij profil do klawiatury
thorctl profile rename STARA NOWA
thorctl profile delete NAZWA
thorctl remap list [--all]               przemapowane klawisze (--all: wszystkie)
thorctl remap set KLAWISZ=AKCJA ...      zmień klawisze i wyślij do klawiatury
thorctl remap reset [KLAWISZ ...]        przywróć domyślne (wszystkie albo wybrane)
thorctl macro list | set [NR] NAZWA SEKWENCJA [--delay MS] | delete [NR]
thorctl sleep [off|30s|1m|90s|2m|3m|4m|5m|10m|15m|20m]   uśpienie w trybie bezprzewodowym (bez wartości: pokaż)
thorctl debounce [1-5]                   eliminacja drgań styków (bez wartości: pokaż)
thorctl double-key [off|on|10-127]       ignoruj ponowne wciśnięcie tego samego klawisza przez N ms
thorctl factory-reset --yes              przywróć ustawienia fabryczne
thorctl restore PLIK                     przywróć ustawienia z kopii
thorctl map                              (tylko Linux, dla programistów) mapowanie klawiszy
--dry-run                                pokaż, co zostałoby wysłane, nic nie zmieniaj
--json                                   wynik jako JSON (błąd: {"error": "…"}, kod wyjścia 1)
```

Przykłady:
```bash
thorctl effect statyczny --color 00ff00 --brightness 4     # zielone podświetlenie
thorctl effect oddychajacy --multicolor --speed 2          # oddychanie w kolorach tęczy
thorctl perkey set all=000000 wasd=ff0000 arrows=0000ff    # tylko WASD na czerwono i strzałki na niebiesko
thorctl effect off                                         # wyłącz podświetlenie
thorctl profile save Gry && thorctl profile apply Gry      # profile
thorctl status --json | jq -r .effect_name                 # bieżący efekt, np. dla paska stanu
thorctl remap set capslock=ctrl f12=media:volup pause=off  # Caps Lock jako Ctrl, F12 = głośniej, Pause wyłączony
thorctl macro set Kopiuj "+ctrl c -ctrl" && thorctl remap set f1=macro:1x2
```

Nazwy efektów można pisać bez polskich znaków, skracać (`odd`, `waz`) lub podawać po angielsku.

Akcje dla `remap set`: klawisz (`A`, `ESC`, `F5`…), skrót (`ctrl+c`, `ctrl+shift+esc`, `win+d`),
sam modyfikator (`ctrl`, `leftshift`), `off`, `default`, `fn`,
`media:volup|voldown|mute|playpause|stop|next|prev|mail|calc|browser|computer|wwwhome|wwwsearch`,
`mouse:left|right|middle|back|forward`, `macro:1` albo `macro:1x3` (3 powtórzenia).
Sekwencja makra: `A B C` (stuknięcia), `+CTRL C -CTRL` (wciśnij / puść), `200ms` (pauza po poprzednim
zdarzeniu); `--delay` ustawia pauzę po każdym zdarzeniu (domyślnie 20 ms).

Obecne ograniczenia: jedno makro (nr 1) – z nagrań nie wynika jeszcze, jak klawiatura adresuje kolejne.
Przypisanie klawisza, skrótu, wyłączenie, *głośniej* i *lewy przycisk myszy* są potwierdzone nagraniami
USB programu Genesis; pozostałe klawisze multimedialne i przyciski myszy używają tego samego formatu.

`--json` działa z `info`, `status`, `effects`, `keys`, `profile …`, `remap …`, `macro …`, `sleep`, `debounce`, `double-key`, `factory-reset`, `effect`, `perkey` i `restore`.
Po zmianie wynik zawiera stan `before` i `after` oraz ścieżkę kopii (`backup`).
Profile to zwykłe pliki JSON, więc można je też edytować ręcznie:
```json
{ "name": "Gry", "effect": 21, "keys": { "W": "ff0000", "A": "ff0000", "S": "ff0000", "D": "ff0000" } }
{ "name": "Praca", "effect": 2, "brightness": 2, "speed": 1, "color": "00b7ff" }
```

---

## Rozwiązywanie problemów

**„Nie znaleziono klawiatury”**
Sprawdź, czy klawiatura jest podłączona kablem USB albo czy odbiornik jest w porcie, a klawiatura
przełączona na 2,4 GHz i obudzona (naciśnij klawisz). Na Linuksie `lsusb | grep -E "331a|3554"`
powinno pokazać `331a:5023` (kabel) albo `3554:fa09` (odbiornik). Po aktualizacji zainstaluj
regułę udev ponownie (`./install.sh`) – obejmuje teraz także odbiornik.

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

Pliki: `backup-*.bin` – kopie ustawień klawiatury sprzed każdej zmiany (zostaje 50 najnowszych),
`colors_0a.bin` – kolory efektów, `perkey.json` – ostatni układ Własny, `profiles/*.json` – profile
(`profiles/active` – ostatnio użyty), `keymap.json` i `macros.json` – przemapowanie klawiszy i makro
(klawiatury nie da się o nie zapytać, więc program trzyma kopię), `gui.json` – ustawienia okna.

---

## Dla programistów

### Budowa projektu

| Katalog | Zawartość |
|---|---|
| `thor-core` | biblioteka: protokół USB, efekty, kolory, mapa klawiszy, informacje o urządzeniu |
| `thorctl` | program w wierszu poleceń |
| `thor-gui` | okno w Qt 6 / QML przez [cxx-qt](https://github.com/KDAB/cxx-qt); `cpp/app.cpp` uruchamia program (ikona w zasobniku, jedna kopia) |
| `openrgb` | natywny kontroler [OpenRGB](openrgb/README.md) (C++) i jego test protokołu |
| `dist`, `packaging` | reguła udev, skrót do menu, ikony, pliki dla [cargo-packager](https://github.com/crabnebula-dev/cargo-packager): szablon instalatora Windows (`packaging/windows/installer.nsi`, NSIS) z 15 językami (`packaging/windows/nsis`), `Info.plist` dla macOS, skrót do menu dla `.deb` |
| `.github/workflows/build.yml` | automatyczne budowanie paczek dla 6 platform |

Dostęp do klawiatury: na Linuksie przez `hidraw` (bez dodatkowych bibliotek),
na Windows i macOS przez [hidapi](https://crates.io/crates/hidapi).

### Testy

```bash
cargo test -p thor-core -p thorctl
bash openrgb/tests/run.sh
```
Testy porównują bajt po bajcie ramki generowane przez program – i przez kontroler OpenRGB – z ramkami
nagranymi z oryginalnego programu Genesis (przełączanie 19 efektów, kolor, tryb wielokolorowy, kolory
klawiszy). Sprawdzają też profile i rotację kopii zapasowych.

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
git commit -am "Wersja 1.3.0"
git tag v1.3.0
git push && git push --tags
```
GitHub Actions zbuduje paczki dla wszystkich systemów i doda je do zakładki Releases.

### Budowanie paczek u siebie

Paczki robi [cargo-packager](https://github.com/crabnebula-dev/cargo-packager);
konfiguracja jest w `thor-gui/Cargo.toml` (`[package.metadata.packager]`).
```bash
cargo install cargo-packager --locked
cargo build --release
cd thor-gui
cargo packager --release -f deb -f pacman     # Linux; wynik w target/packages
```
- **AppImage:** ustaw `QMAKE` (np. `/usr/lib/qt6/bin/qmake`) i `QML_SOURCES_PATHS=$PWD/qml`,
  potem `cargo packager --release -f appimage` (Qt dołącza wtyczka Qt do linuxdeploy).
- **Instalator Windows:** najpierw `windeployqt --release --qmldir thor-gui/qml --dir target\qtdeploy
  target\release\thor-gui.exe` (pliki Qt trafią obok `thor-gui.exe`); opcjonalnie ustaw
  `THOR230_VCREDIST` na ścieżkę do `vc_redist.x64.exe`, żeby dołączyć Visual C++ Runtime;
  potem `cargo packager --release -f nsis`. Hook potrzebuje `sh` (Git for Windows).
- **macOS:** `cargo packager --release -f app -f dmg` – przed zrobieniem `.dmg`
  `packaging/qt-deploy-hook.sh` uruchamia `macdeployqt` na aplikacji i podpisuje ją ad-hoc.

### Wygląd okna

Domyślnie używany jest styl Fusion (dopasowuje się do jasnego i ciemnego motywu systemu).
W KDE Plasma z pakietem `qqc2-desktop-style` możesz użyć stylu KDE:
`QT_QUICK_CONTROLS_STYLE=org.kde.desktop thor-gui`.

## Licencja

[MIT](LICENSE) – możesz swobodnie używać, zmieniać i rozpowszechniać program.
