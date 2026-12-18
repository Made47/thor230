# Thor 230 – RGB lighting control for the Genesis Thor 230 TKL Wireless keyboard

*[Wersja polska](README.pl.md)*

An unofficial, open-source tool for controlling the RGB lighting of the **Genesis Thor 230 TKL Wireless**
keyboard on **Linux, Windows and macOS**. Genesis only ships a Windows app. This one runs everywhere
and comes with a graphical interface (GUI) and a command-line tool (`thorctl`).

> This project is not affiliated with Genesis / Natec. The protocol was worked out by recording the
> USB traffic of the official app. The program only sends the same commands the official app sends,
> and it saves a backup of the keyboard settings before every change. Still, use it at your own risk.

> **Built with AI:** this application (code, protocol analysis and documentation) was created with
> the help of artificial intelligence (Claude by Anthropic) and reviewed and tested by the author.

## Features

- **16 lighting effects** (Static, Breathing, Neon, Sine Wave, Snake, Radar…) with adjustable
  brightness, speed and color (single color or rainbow)
- **Custom mode**: a separate color for every key, pick keys with the mouse on a keyboard drawing,
  ready-made groups (WASD, arrows, F1–F12, digits…), save and load layouts
- **Device information**: model, firmware version, connection type
- **15 languages**: Polish, English, Czech, Slovak, Ukrainian, Russian, Romanian, Hungarian,
  Lithuanian, Bulgarian, Dutch, Portuguese, German, French and Spanish (system language by default)

## Important: the keyboard must be connected with the USB cable

The lighting can only be changed while the keyboard is connected with the **USB cable**.
Through the 2.4 GHz receiver the keyboard uses a different protocol, which is not supported.

| Connection | USB ID | Supported |
|---|---|---|
| USB cable | `331a:5023` | yes |
| 2.4 GHz receiver | `3554:fa09` | no (only shown in the Device information tab) |

---

## Download

Ready-to-use files are in **[Releases](../../releases/latest)** (right side of the project page).

| System | Intel / AMD PCs (x86-64) | ARM64 computers |
|---|---|---|
| Linux | `thor230-linux-x86_64.tar.gz` | `thor230-linux-aarch64.tar.gz` |
| Windows 10 / 11 | `thor230-windows-x86_64.zip` | `thor230-windows-arm64.zip` (experimental) |
| macOS 12 or newer | `thor230-macos-x86_64.dmg` (Intel) | `thor230-macos-arm64.dmg` (Apple M1/M2/M3/M4) |

### Windows

1. Extract the `.zip` file anywhere.
2. Run `thor-gui.exe`.
3. The program is not code-signed, so Windows may show a SmartScreen warning:
   click **More info → Run anyway**.
4. If you get an error about a missing `VCRUNTIME140.dll`, install the
   [Microsoft Visual C++ Redistributable](https://aka.ms/vc14/vc_redist.x64.exe)
   (on ARM64 PCs: [ARM64 version](https://aka.ms/vc14/vc_redist.arm64.exe)).

Close the official Genesis app if it is running – both at once may interfere with each other.

### macOS

1. Open the `.dmg` file and drag **Thor 230** into **Applications**.
2. The app is not notarized by Apple, so the first time **right-click it → Open → Open**.
   If that does not help, run in Terminal:
   ```bash
   xattr -dr com.apple.quarantine "/Applications/Thor 230.app"
   ```
3. If the app does not see the keyboard, allow it in
   **System Settings → Privacy & Security → Input Monitoring**.

The command-line tool is inside the app: `/Applications/Thor 230.app/Contents/MacOS/thorctl`.

### Linux

The prebuilt package needs Qt 6 from your distribution:

| Distribution | Command |
|---|---|
| Fedora | `sudo dnf install qt6-qtbase qt6-qtdeclarative` |
| Ubuntu 24.04+ / Debian 12+ | `sudo apt install qml6-module-qtquick-controls qml6-module-qtquick-layouts qml6-module-qtquick-dialogs qml6-module-qtquick-window qml6-module-qtquick-templates qml6-module-qtqml-workerscript` |
| Arch / Manjaro / EndeavourOS | `sudo pacman -S qt6-base qt6-declarative` |

Then:
```bash
tar xzf thor230-linux-x86_64.tar.gz
cd thor230-linux-x86_64
./install.sh
```

`install.sh` copies the programs to `~/.local/bin`, adds a **"Thor 230 – lighting"** shortcut to the
application menu and (once, asking for your `sudo` password) installs a udev rule. The rule lets the
program run as a normal user, without `sudo`. **After installing, unplug the keyboard cable and plug
it back in.**

If the package does not start on your distribution, build the program yourself (below) – it only
takes a few commands.

---

## Building from source

You need **Rust 1.82 or newer**, **Qt 6** (Base and Declarative/QML modules) and a C++ compiler.
The first build takes a few minutes, because the Rust ↔ Qt bindings
([cxx-qt](https://github.com/KDAB/cxx-qt)) are built too. Later builds are fast.

Get the code:
```bash
git clone https://github.com/Made47/thor230.git
cd thor230
```
(or use **Code → Download ZIP** and extract it)

### Fedora

```bash
sudo dnf install cargo rust gcc-c++ qt6-qtbase-devel qt6-qtdeclarative-devel
./install.sh
```

### Ubuntu 24.04+ / Debian 12+ / Linux Mint 22+ / Pop!_OS

The Rust packages in Ubuntu and Debian are usually too old, so install Rust with
[rustup](https://rustup.rs) (the official Rust installer, no `sudo` needed):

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

### Other Linux distributions

Install Rust (preferably with [rustup](https://rustup.rs)), a C++ compiler and the development
packages for Qt 6 Base and Qt 6 Declarative, then run `./install.sh`.
If the build says it cannot find Qt, point it to Qt 6's `qmake`, e.g.:
```bash
export QMAKE=/usr/lib64/qt6/bin/qmake     # Fedora/openSUSE
export QMAKE=/usr/lib/qt6/bin/qmake       # Debian/Ubuntu/Arch
```

### Build only (without installing)

```bash
cargo build --release
./target/release/thor-gui          # GUI
./target/release/thorctl info      # command line
```
Without the udev rule (installed by `install.sh`, file `dist/70-thor230.rules`) only `root` can
access the keyboard.

### Windows

1. Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
   (the *Desktop development with C++* workload).
2. Install [Rust](https://rustup.rs).
3. Install Qt 6.8 with the online installer from [qt.io](https://www.qt.io/download-qt-installer-oss),
   choosing **MSVC 2022 64-bit**.
4. In a terminal (adjust the path to your Qt installation):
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

## Usage

### GUI

Start **Thor 230 – lighting** from the application menu (Linux), `thor-gui.exe` (Windows)
or **Thor 230** in Applications (macOS). Tabs:

- **Effect** – choose an effect, brightness, speed and color, then *Apply*
- **Custom (per-key)** – select keys on the drawing, pick a color, *Apply*
- **Device information** – model, firmware version, connection
- **Settings** – application language

### Command line (`thorctl`)

```text
thorctl info                             model, firmware version, program version
thorctl status                           current effect and settings
thorctl effects                          list of effects
thorctl effect NAME|NO [--brightness 0-4] [--speed 0-4] [--color RRGGBB | --multicolor]
thorctl perkey fill RRGGBB               all keys in one color
thorctl perkey set A=ff0000 wasd=00ff00  selected keys or groups
thorctl keys                             key and group names
thorctl restore FILE                     restore settings from a backup
thorctl map                              (Linux only, for developers) key mapping
--dry-run                                show what would be sent, change nothing
```

Examples:
```bash
thorctl effect static --color 00ff00 --brightness 4        # green lighting
thorctl effect breathing --multicolor --speed 2            # rainbow breathing
thorctl perkey set all=000000 wasd=ff0000 arrows=0000ff    # only WASD red and arrows blue
thorctl effect off                                         # lighting off
```
Effect names can be given in English or Polish (with or without Polish characters) and shortened
(`breath`, `snake`).

---

## Troubleshooting

**"Keyboard not found"**
Make sure the keyboard is connected with the **USB cable**, not only through the receiver.
On Linux, `lsusb | grep 331a` should show `331a:5023`.

**"No access" (Linux)**
The udev rule is not installed or has not taken effect. Run `./install.sh`, or manually:
```bash
sudo cp dist/70-thor230.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
```
then unplug and replug the keyboard cable. Do not run the GUI with `sudo`.

**The lighting changed to something strange**
Before every change the program saves a backup of the keyboard settings (`backup-*.bin`, see below).
Restore it with `thorctl restore PATH/backup-….bin`.

**Something doesn't work on your system**
Open an issue in the **Issues** tab: include your system, program version (`thorctl --version`)
and the output of `thorctl info`.

---

## Where the program stores data

| System | Directory |
|---|---|
| Linux | `~/.config/thorctl/` |
| Windows | `%APPDATA%\thorctl\` |
| macOS | `~/Library/Application Support/thorctl/` |

Files: `backup-*.bin` – backups of the keyboard settings taken before each change, `colors_0a.bin` –
effect colors, `perkey.json` – last Custom layout, `gui.json` – selected language.

---

## For developers

### Project layout

| Directory | Contents |
|---|---|
| `thor-core` | library: USB protocol, effects, colors, key map, device information |
| `thorctl` | command-line tool |
| `thor-gui` | Qt 6 / QML GUI using [cxx-qt](https://github.com/KDAB/cxx-qt) |
| `dist`, `packaging` | udev rule, menu shortcut, Linux/macOS packaging files |
| `.github/workflows/build.yml` | automatic builds for 6 platforms |

Keyboard access: `hidraw` on Linux (no extra libraries), [hidapi](https://crates.io/crates/hidapi)
on Windows and macOS.

### Tests

```bash
cargo test -p thor-core
```
The tests compare, byte for byte, the frames generated by the program with frames recorded from the
official Genesis app (switching 19 effects, color, multicolor mode, per-key colors).

### Adding a language

Each language is a separate file `thor-gui/qml/lang/Lang_<code>.qml`.

1. Copy `Lang_en.qml` to, for example, `Lang_it.qml`.
2. Change `code` (`"it"`) and `name` (the language's own name, e.g. `"Italiano"`).
3. Translate the **values** in `strings` and `effects`. Leave the keys on the left (the original
   Polish texts) unchanged.
4. `cargo build --release` – the language is detected automatically, no code changes needed.

Missing translations fall back to English.

### Releasing a new version

Change `version` in the top-level `Cargo.toml`, then:
```bash
git commit -am "Version 1.0.1"
git tag v1.0.1
git push && git push --tags
```
GitHub Actions builds packages for all systems and adds them to Releases.

### Window style

The Fusion style is used by default (it follows the system's light or dark palette).
On KDE Plasma with `qqc2-desktop-style` installed you can use the KDE style:
`QT_QUICK_CONTROLS_STYLE=org.kde.desktop thor-gui`.

## License

[MIT](LICENSE) – you are free to use, modify and distribute this program.
