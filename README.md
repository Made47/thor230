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
- **Custom mode**: a separate color for every key, painted with the mouse on a keyboard drawing –
  brush, rectangle, gradient and replace-color tools, undo/redo (Ctrl+Z / Ctrl+Y), ready-made groups
  (WASD, arrows, F1–F12, digits…), save and load layouts
- **Key remapping and macros**: any key can become another key, a shortcut (Ctrl+C…), a media key,
  a mouse button, a macro (recorded in the app, with repeats) or be turned off – stored in the keyboard
- **Keyboard settings**: sleep time in wireless mode, debounce, double key (chatter filter), restoring factory settings
- **Profiles**: save the current lighting under a name and switch with one click – in the window,
  from the tray icon or with `thorctl profile apply NAME`
- **System tray and autostart**: the program can live in the tray, start with the system and apply
  a chosen profile whenever the keyboard is plugged in
- **Update check**: a notice when a new version is published on GitHub (can be turned off)
- **JSON output** in `thorctl` (`--json`) for scripts, status bars and home automation
- **OpenRGB**: a native controller for [OpenRGB](openrgb/README.md) is included
- **Device information**: model, firmware version, connection type
- **15 languages**: Polish, English, Czech, Slovak, Ukrainian, Russian, Romanian, Hungarian,
  Lithuanian, Bulgarian, Dutch, Portuguese, German, French and Spanish (system language by default)

## Connection: USB cable or 2.4 GHz receiver

| Connection | USB ID | What works |
|---|---|---|
| USB cable | `331a:5023` | everything |
| 2.4 GHz receiver | `3554:fa09` | lighting (effects, colors, Custom), profiles, sleep, debounce, double key |

Key remapping, macros and *Restore factory settings* need the cable for now (the receiver recordings
of the Genesis app cover only lighting). When both are connected, the cable is used. Through the
receiver the keyboard must be awake – press any key if it doesn't respond. The battery level is
shown only by the keyboard itself (Fn+Enter lights up keys 1–9), so the program can't display it.

---

## Download

Ready-to-use files are in **[Releases](../../releases/latest)** (right side of the project page).

| System | Intel / AMD PCs (x86-64) | ARM64 computers |
|---|---|---|
| Linux – Ubuntu 24.04+, Debian 13+, Mint 22+ | `thor230-linux-x86_64.deb` | `thor230-linux-aarch64.deb` |
| Linux – Arch, Manjaro, EndeavourOS | `thor230-linux-x86_64.PKGBUILD` (+ `-pacman.tar.gz`) | `thor230-linux-aarch64.PKGBUILD` |
| Linux – any distribution | `thor230-linux-x86_64.AppImage` or `.tar.gz` | `thor230-linux-aarch64.AppImage` or `.tar.gz` |
| Windows 10 / 11 | `thor230-windows-x86_64-setup.exe` (installer) or `.zip` | `thor230-windows-arm64-setup.exe` or `.zip` (experimental) |
| macOS 12 or newer | `thor230-macos-x86_64.dmg` (Intel) or `.app.zip` | `thor230-macos-arm64.dmg` (Apple M1/M2/M3/M4) or `.app.zip` |

All packages are built by GitHub Actions with
[cargo-packager](https://github.com/crabnebula-dev/cargo-packager).

### Windows

**Installer (recommended):** run `thor230-windows-x86_64-setup.exe`.

- It installs for the current user (no administrator rights needed) into
  `%LOCALAPPDATA%\Programs\Thor 230` – the folder can be changed.
- On the **Additional options** page: start with Windows (in the tray) and **add `thorctl` to `PATH`**
  (open a new terminal window afterwards); on the last page: desktop shortcut.
- A version installed by the old installer (up to 1.2.0) is removed automatically first.
- Silent install: `thor230-windows-x86_64-setup.exe /S` – add `/AUTOSTART` and/or `/ADDTOPATH`
  for the options above.
- If the system is missing the Microsoft Visual C++ Runtime, the installer installs it
  (Windows will ask for permission).
- Installing a newer version over the old one is an update – settings and profiles are kept.
- Uninstall from **Settings → Apps** like any other program; your settings in `%APPDATA%\thorctl`
  are kept unless you tick **Delete the application data** in the uninstaller.
- The installer speaks 15 languages and picks the language of Windows.

**Without installing:** extract the `.zip` file anywhere and run `thor-gui.exe`. If you get an
error about a missing `VCRUNTIME140.dll`, install the
[Microsoft Visual C++ Redistributable](https://aka.ms/vc14/vc_redist.x64.exe)
(on ARM64 PCs: [ARM64 version](https://aka.ms/vc14/vc_redist.arm64.exe)).

The program is not code-signed, so Windows may show a SmartScreen warning:
click **More info → Run anyway**.

Close the official Genesis app if it is running – both at once may interfere with each other.

### macOS

1. Open the `.dmg` file and drag **Thor 230** into **Applications**
   (or extract `thor230-macos-*.app.zip` and move **Thor 230.app** there yourself).
2. The app is not notarized by Apple, so the first time **right-click it → Open → Open**.
   If that does not help, run in Terminal:
   ```bash
   xattr -dr com.apple.quarantine "/Applications/Thor 230.app"
   ```
3. If the app does not see the keyboard, allow it in
   **System Settings → Privacy & Security → Input Monitoring**.

The command-line tool is inside the app: `/Applications/Thor 230.app/Contents/MacOS/thorctl`.

### Linux

**Ubuntu / Debian / Linux Mint (`.deb`)** – Qt is installed automatically as a dependency:
```bash
sudo apt install ./thor230-linux-x86_64.deb
```

**Arch / Manjaro / EndeavourOS (pacman)** – download the `.PKGBUILD` file (the `-pacman.tar.gz`
archive is downloaded by `makepkg` itself, or you can put it next to it):
```bash
mkdir thor230 && cd thor230
mv ~/Downloads/thor230-linux-x86_64.PKGBUILD PKGBUILD
makepkg -si
```

The `.deb` and pacman packages install `thor-gui` and `thorctl` into `/usr/bin`, a menu shortcut and
the udev rule. **After installing, unplug the keyboard cable and plug it back in.**

**AppImage (any distribution, Qt included):**
```bash
chmod +x thor230-linux-x86_64.AppImage
./thor230-linux-x86_64.AppImage
```
The AppImage cannot install the udev rule – without it the keyboard only works with `sudo`. Install
the rule once (the GUI shows this command when it cannot access the keyboard):
```bash
printf '%s\n' 'KERNEL=="hidraw*", ATTRS{idVendor}=="331a", ATTRS{idProduct}=="5023", TAG+="uaccess"' \
  'KERNEL=="hidraw*", ATTRS{idVendor}=="3554", ATTRS{idProduct}=="fa09", TAG+="uaccess"' \
  | sudo tee /etc/udev/rules.d/70-thor230.rules
sudo udevadm control --reload-rules && sudo udevadm trigger
```

**`.tar.gz` with `install.sh` (e.g. Fedora)** – needs Qt 6 from your distribution:

| Distribution | Command |
|---|---|
| Fedora | `sudo dnf install qt6-qtbase qt6-qtdeclarative` |
| Ubuntu 24.04+ / Debian 12+ | `sudo apt install qml6-module-qtquick-controls qml6-module-qtquick-layouts qml6-module-qtquick-dialogs qml6-module-qtquick-window qml6-module-qtquick-templates qml6-module-qtqml-workerscript libqt6widgets6 libqt6network6` |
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
- **Custom (per-key)** – paint the keys, then *Apply*. Tools:
  - *Brush* – click or drag over keys
  - *Rectangle* – drag a rectangle, keys inside get the brush color
  - *Gradient* – drag a line, keys get a blend from the brush color to *Color 2*
  - *Replace color* – click a key, its color changes to the brush color on the whole keyboard
  - right click picks the color of a key; *Undo* / *Redo* (Ctrl+Z / Ctrl+Y)
- **Keys** – click a key on the drawing and choose what it does: *Default*, *Another key / shortcut*
  (with Ctrl/Shift/Alt/Win), *Media*, *Mouse button*, *Macro* (with repeats), *Fn* or *Disabled*.
  The macro editor records what you type (including pauses) or takes a text sequence. *Apply* sends
  the whole layout to the keyboard, which keeps it – also when used with other computers.
- **Profiles** – *Save current as…* stores what the keyboard shows now (effect with its settings, or
  the colors of all keys in Custom mode); double-click or *Apply* to switch, plus rename and delete
- **Device information** – model, firmware version, connection; keyboard settings: sleep in wireless
  mode (off, 30 s – 20 min), debounce (Stage 1–5), double key (off or 10–127 ms: a second press of the
  same key within that time is ignored) and *Restore factory settings…*
- **Settings** – language, system tray, autostart, profile to apply when the keyboard is connected,
  update check

#### System tray and autostart

With the tray icon enabled (default), closing the window keeps the program running in the tray.
Click the icon to open the window; its menu lists your profiles, *Turn lighting off* and *Quit*.
*Start with the system* adds the program to autostart (it starts hidden in the tray):

| System | Autostart entry |
|---|---|
| Linux | `~/.config/autostart/thor-gui.desktop` (KDE, GNOME, XFCE, …) |
| Windows | `Thor230` value in `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` |
| macOS | `~/Library/LaunchAgents/pl.thor230.gui.plist` |

You can also start it hidden yourself: `thor-gui --minimized`. Starting the program a second time
only brings up the window of the one already running. On GNOME the tray icon needs the
*AppIndicator* extension (Ubuntu ships it; on Fedora with GNOME install it). KDE Plasma works out of the box.

*When the keyboard is connected, apply profile* re-applies a profile (or the last used one) every
time the keyboard is plugged in with the cable – and at program start if it is already connected.

#### Update check

At most once a day the program asks the GitHub API for the number of the latest release
(`api.github.com/repos/Made47/thor230/releases/latest`) and shows a bar with a *Download* button if
there is a newer version. Nothing else is sent. Turn it off in *Settings → Updates*.

### Command line (`thorctl`)

```text
thorctl info                             model, firmware version, program version
thorctl status                           current effect and settings
thorctl effects                          list of effects
thorctl effect NAME|NO [--brightness 0-4] [--speed 0-4] [--color RRGGBB | --multicolor]
thorctl perkey fill RRGGBB               all keys in one color
thorctl perkey set A=ff0000 wasd=00ff00  selected keys or groups
thorctl keys                             key and group names
thorctl profile list                     saved profiles (* = last used)
thorctl profile show NAME                profile settings
thorctl profile save NAME                save the current keyboard state as a profile
thorctl profile apply NAME               send a profile to the keyboard
thorctl profile rename OLD NEW
thorctl profile delete NAME
thorctl remap list [--all]               remapped keys (--all: every key)
thorctl remap set KEY=ACTION ...         change keys and send to the keyboard
thorctl remap reset [KEY ...]            back to defaults (all or selected keys)
thorctl macro list | set [N] NAME SEQUENCE [--delay MS] | delete [N]
thorctl sleep [off|30s|1m|90s|2m|3m|4m|5m|10m|15m|20m]   sleep in wireless mode (no value: show)
thorctl debounce [1-5]                   switch debounce (no value: show)
thorctl double-key [off|on|10-127]       ignore a repeated press of the same key for N ms
thorctl factory-reset --yes              restore factory settings
thorctl restore FILE                     restore settings from a backup
thorctl map                              (Linux only, for developers) key mapping
--dry-run                                show what would be sent, change nothing
--json                                   machine-readable output (errors: {"error": "…"}, exit code 1)
```

Examples:
```bash
thorctl effect static --color 00ff00 --brightness 4        # green lighting
thorctl effect breathing --multicolor --speed 2            # rainbow breathing
thorctl perkey set all=000000 wasd=ff0000 arrows=0000ff    # only WASD red and arrows blue
thorctl effect off                                         # lighting off
thorctl profile save Gaming && thorctl profile apply Gaming  # profiles
thorctl status --json | jq -r .effect_name                 # current effect for a status bar
thorctl remap set capslock=ctrl f12=media:volup pause=off  # Caps Lock as Ctrl, F12 = volume up, Pause off
thorctl macro set Copy "+ctrl c -ctrl" && thorctl remap set f1=macro:1x2
```

Effect names can be given in English or Polish (with or without Polish characters) and shortened
(`breath`, `snake`).

Actions for `remap set`: a key (`A`, `ESC`, `F5`…), a shortcut (`ctrl+c`, `ctrl+shift+esc`, `win+d`),
a modifier alone (`ctrl`, `leftshift`), `off`, `default`, `fn`,
`media:volup|voldown|mute|playpause|stop|next|prev|mail|calc|browser|computer|wwwhome|wwwsearch`,
`mouse:left|right|middle|back|forward`, `macro:1` or `macro:1x3` (repeated 3 times).
Macro sequence: `A B C` (taps), `+CTRL C -CTRL` (press / release), `200ms` (pause after the previous
event); `--delay` sets the pause after every event (default 20 ms).

Current limits: one macro (no. 1) – the recordings don't show yet how the keyboard addresses more.
Remapping to a key, a shortcut, *off*, *volume up* and the *left mouse button* is confirmed with USB
recordings of the Genesis app; the other media keys and mouse buttons use the same format.

`--json` works with `info`, `status`, `effects`, `keys`, `profile …`, `remap …`, `macro …`, `sleep`, `debounce`, `double-key`, `factory-reset`, `effect`, `perkey` and `restore`.
After a change the output contains the state `before` and `after` and the path of the `backup`.
Profiles are plain JSON files, so you can also edit them by hand:
```json
{ "name": "Gaming", "effect": 21, "keys": { "W": "ff0000", "A": "ff0000", "S": "ff0000", "D": "ff0000" } }
{ "name": "Work", "effect": 2, "brightness": 2, "speed": 1, "color": "00b7ff" }
```

---

## Troubleshooting

**"Keyboard not found"**
Make sure the keyboard is connected with the USB cable, or that the receiver is plugged in and the
keyboard is switched to 2.4 GHz mode and awake (press a key). On Linux, `lsusb | grep -E "331a|3554"`
should show `331a:5023` (cable) or `3554:fa09` (receiver). After updating, install the udev rule
again (`./install.sh`) – it now covers the receiver too.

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

Files: `backup-*.bin` – backups of the keyboard settings taken before each change (the newest 50 are
kept), `colors_0a.bin` – effect colors, `perkey.json` – last Custom layout, `profiles/*.json` –
profiles (`profiles/active` – the last used one), `keymap.json` and `macros.json` – key remapping
and macro (the keyboard can't be asked for them, so the program keeps a copy), `gui.json` – GUI settings.

---

## For developers

### Project layout

| Directory | Contents |
|---|---|
| `thor-core` | library: USB protocol, effects, colors, key map, device information |
| `thorctl` | command-line tool |
| `thor-gui` | Qt 6 / QML GUI using [cxx-qt](https://github.com/KDAB/cxx-qt); `cpp/app.cpp` starts the app (tray icon, single instance) |
| `openrgb` | native [OpenRGB](openrgb/README.md) controller (C++) and its protocol test |
| `dist`, `packaging` | udev rule, menu shortcut, icons, [cargo-packager](https://github.com/crabnebula-dev/cargo-packager) files: Windows installer template (`packaging/windows/installer.nsi`, NSIS) and its 15 languages (`packaging/windows/nsis`), macOS `Info.plist`, `.deb` desktop file |
| `.github/workflows/build.yml` | automatic builds for 6 platforms |

Keyboard access: `hidraw` on Linux (no extra libraries), [hidapi](https://crates.io/crates/hidapi)
on Windows and macOS.

### Tests

```bash
cargo test -p thor-core -p thorctl
bash openrgb/tests/run.sh
```
The tests compare, byte for byte, the frames generated by the program – and by the OpenRGB controller –
with frames recorded from the official Genesis app (switching 19 effects, color, multicolor mode,
per-key colors). They also cover profiles and backup rotation.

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
git commit -am "Version 1.3.0"
git tag v1.3.0
git push && git push --tags
```
GitHub Actions builds packages for all systems and adds them to Releases.

### Building packages locally

Packages are made with [cargo-packager](https://github.com/crabnebula-dev/cargo-packager);
its configuration is in `thor-gui/Cargo.toml` (`[package.metadata.packager]`).
```bash
cargo install cargo-packager --locked
cargo build --release
cd thor-gui
cargo packager --release -f deb -f pacman     # Linux; output in target/packages
```
- **AppImage:** set `QMAKE` (e.g. `/usr/lib/qt6/bin/qmake`) and
  `QML_SOURCES_PATHS=$PWD/qml`, then `cargo packager --release -f appimage`
  (the linuxdeploy Qt plugin bundles Qt).
- **Windows installer:** run `windeployqt --release --qmldir thor-gui/qml --dir target\qtdeploy
  target\release\thor-gui.exe` first (Qt files go next to `thor-gui.exe`); optionally set
  `THOR230_VCREDIST` to the path of `vc_redist.x64.exe` to bundle the Visual C++ Runtime;
  then `cargo packager --release -f nsis`. The hook needs `sh` (Git for Windows).
- **macOS:** `cargo packager --release -f app -f dmg` – before the `.dmg` is made,
  `packaging/qt-deploy-hook.sh` runs `macdeployqt` on the app and signs it ad-hoc.

### Window style

The Fusion style is used by default (it follows the system's light or dark palette).
On KDE Plasma with `qqc2-desktop-style` installed you can use the KDE style:
`QT_QUICK_CONTROLS_STYLE=org.kde.desktop thor-gui`.

## License

[MIT](LICENSE) – you are free to use, modify and distribute this program.
