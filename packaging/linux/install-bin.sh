#!/usr/bin/env bash
# Instalacja gotowych plików (bez kompilacji) w ~/.local + reguła udev (sudo, raz).
# Wymaga Qt 6 z systemu, np. Fedora: sudo dnf install qt6-qtbase qt6-qtdeclarative
#                          Ubuntu/Debian: sudo apt install qml6-module-qtquick-controls qml6-module-qtquick-layouts \
#                                         qml6-module-qtquick-dialogs qml6-module-qtquick-window libqt6widgets6 libqt6network6
set -euo pipefail
cd "$(dirname "$0")"
install -Dm755 thorctl  "$HOME/.local/bin/thorctl"
install -Dm755 thor-gui "$HOME/.local/bin/thor-gui"
install -Dm644 thor-gui.desktop "$HOME/.local/share/applications/thor-gui.desktop"
# także przy aktualizacji (nowa wersja reguły obejmuje odbiornik 2.4 GHz)
if ! cmp -s 70-thor230.rules /etc/udev/rules.d/70-thor230.rules; then
    echo "Instaluję regułę udev (wymaga sudo)..."
    sudo install -m644 70-thor230.rules /etc/udev/rules.d/70-thor230.rules
    sudo udevadm control --reload-rules && sudo udevadm trigger
fi
echo "Gotowe: thorctl i thor-gui w ~/.local/bin, skrót w menu: „Thor 230 – podświetlenie”."
