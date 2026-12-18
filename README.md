# thor230 – podświetlenie Genesis Thor 230 TKL Wireless (Rust + Qt 6) – Linux, Windows, macOS

Przepisana na Rust wersja `thorctl.py` i `thor_gui.py`. Protokół jest ten sam, co ustalony z nagrań
programu Genesis: ramki wysyłane do klawiatury są bajt w bajt identyczne (sprawdzają to testy).

| Część | Co to jest |
|---|---|
| `thor-core` | biblioteka: protokół, efekty, kolory, mapa klawiszy, informacje o urządzeniu |
| `thorctl` | program konsolowy (te same polecenia co wersja w Pythonie) |
| `thor-gui` | GUI w Qt 6 (QML) przez [cxx-qt](https://github.com/KDAB/cxx-qt): zakładki Efekt, Własny (per-key), Informacje o urządzeniu, Ustawienia (15 języków) |

Sterowanie działa, gdy klawiatura jest podłączona **kablem USB** (`331a:5023`).
Przez odbiornik 2.4 GHz (`3554:fa09`) protokół jest inny i nie jest obsługiwany.

## Systemy i gotowe paczki

| System | x86-64 | ARM64 | Dostęp do klawiatury |
|---|---|---|---|
| Linux | `thor230-linux-x86_64.tar.gz` | `thor230-linux-aarch64.tar.gz` | hidraw + reguła udev |
| Windows 10/11 | `thor230-windows-x86_64.zip` | `thor230-windows-arm64.zip` (eksperymentalnie) | hidapi, bez sterowników |
| macOS 12+ | `thor230-macos-x86_64.dmg` | `thor230-macos-arm64.dmg` (Apple Silicon) | hidapi (IOKit) |

Paczki buduje GitHub Actions (`.github/workflows/build.yml`): wrzuć projekt do repozytorium na GitHubie,
a po każdym pushu pliki pojawią się w zakładce **Actions → Build → Artifacts**. Tag `v1.0.0`
(`git tag v1.0.0 && git push --tags`) dodatkowo tworzy **Release** ze wszystkimi paczkami.

- **Linux (paczka):** potrzebny Qt 6 z systemu (Fedora: `sudo dnf install qt6-qtbase qt6-qtdeclarative`),
  potem `./install.sh` z rozpakowanego katalogu. Paczka z Ubuntu 24.04 działa na nowszych dystrybucjach.
- **Windows:** rozpakuj zip i uruchom `thor-gui.exe` (Qt jest w środku). Program nie jest podpisany,
  więc SmartScreen może pokazać ostrzeżenie: *Więcej informacji → Uruchom mimo to*. Wymaga
  [Visual C++ Redistributable](https://aka.ms/vc14/vc_redist.x64.exe) (na ARM64: `vc_redist.arm64.exe`).
  Zamknij program Genesis, bo oba naraz mogą sobie przeszkadzać.
- **macOS:** otwórz `.dmg`, przeciągnij *Thor 230* do Aplikacji. Aplikacja ma tylko podpis ad-hoc,
  więc za pierwszym razem: prawy przycisk → *Otwórz*, albo `xattr -dr com.apple.quarantine "/Applications/Thor 230.app"`.
  Jeśli klawiatura nie jest widoczna, zezwól na *Monitorowanie wprowadzania* (Ustawienia → Prywatność i ochrona).
  `thorctl` jest w `Thor 230.app/Contents/MacOS/thorctl`.

`thorctl map` działa tylko na Linuksie – mapa klawiszy jest już wbudowana, więc na innych systemach nie jest potrzebna.

## Kompilacja na Fedorze

```bash
sudo dnf install cargo rust gcc-c++ qt6-qtbase-devel qt6-qtdeclarative-devel
./install.sh
```

`install.sh` kompiluje wersję release, kopiuje `thorctl` i `thor-gui` do `~/.local/bin`, dodaje skrót
do menu KDE i (raz, przez sudo) regułę udev, dzięki której nie trzeba `sudo`.

Pierwsza kompilacja trwa kilka minut, bo cxx-qt buduje własne wiązania C++.
Jeśli cargo nie znajduje Qt, wskaż qmake: `export QMAKE=/usr/lib64/qt6/bin/qmake`.

Ręcznie:
```bash
cargo build --release
./target/release/thor-gui
./target/release/thorctl info
```

## thorctl

```text
thorctl info                             model, wersja firmware, wersja programu
thorctl status                           bieżący efekt i blok konfiguracji
thorctl effects                          lista efektów
thorctl effect NAZWA|NR [--brightness 0-4] [--speed 0-4] [--color RRGGBB | --multicolor] [--force]
thorctl perkey fill RRGGBB
thorctl perkey set A=ff0000 wasd=00ff00 arrows=0000ff
thorctl keys                             nazwy klawiszy, grup i aliasów
thorctl map [--from N] [--timeout S]     mapowanie indeks -> klawisz (wymaga dostępu do /dev/input)
thorctl restore PLIK                     przywróć blok konfiguracji z kopii
--dry-run                                pokaż ramki, nic nie wysyłaj
```

Nazwy efektów można podawać bez polskich znaków i skracać (`effect odd`, `effect waz`), także po angielsku.

## Kompilacja na Windows / macOS

Zainstaluj Rust (rustup) i Qt 6.8 (instalator Qt online; na Windows wariant MSVC 2022 + Visual Studio Build Tools).
Dodaj katalog `bin` Qt do `PATH` (albo ustaw `QMAKE` na pełną ścieżkę do qmake) i uruchom `cargo build --release`.
Na Windows przed uruchomieniem: `windeployqt --qmldir thor-gui/qml target/release/thor-gui.exe`.

## Pliki

Ustawienia i kopie są w katalogu `thorctl`: Linux `~/.config/thorctl/` (wspólny z wersją w Pythonie),
Windows `%APPDATA%\thorctl\`, macOS `~/Library/Application Support/thorctl/`:
`backup-*.bin` (kopia bloku przed każdym zapisem), `colors_0a.bin` (tabela kolorów efektów),
`perkey.json` (ostatni układ Własny), `gui.json` (język).

## Testy

```bash
cargo test -p thor-core
```

Testy porównują ramki z nagraniami USBPcap programu Genesis: przełączanie 19 efektów, kolor, tryb
wielokolorowy, kolory klawiszy A i B.

## Języki

Każdy język to osobny plik `thor-gui/qml/lang/Lang_<kod>.qml`:
polski, angielski, czeski, słowacki, ukraiński, rosyjski, rumuński, węgierski, litewski, bułgarski,
niderlandzki, portugalski, niemiecki, francuski i hiszpański.

Nowy język:
1. Skopiuj np. `Lang_en.qml` jako `Lang_it.qml`.
2. Zmień `code` i `name` (nazwa w danym języku, np. `Italiano`), przetłumacz wartości w `strings` i `effects`.
   Klucze po lewej stronie to oryginalne teksty polskie – zostaw je bez zmian.
3. `cargo build --release` (albo `./install.sh`) – plik zostanie wykryty automatycznie, bez zmian w kodzie.

Brakujące teksty są pokazywane po angielsku. Przy pierwszym uruchomieniu wybierany jest język systemu
(jeśli jest dostępny), w przeciwnym razie angielski.

## Styl okna

Bez ustawionego `QT_QUICK_CONTROLS_STYLE` GUI używa stylu Fusion (respektuje paletę systemu, także ciemną).
W sesji Plasmy z zainstalowanym `qqc2-desktop-style` działa styl KDE.
