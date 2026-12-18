#!/usr/bin/env bash
# Kompilacja i instalacja w ~/.local (bez sudo) + reguła udev (z sudo, raz).
set -euo pipefail
cd "$(dirname "$0")"

if ! command -v qmake6 >/dev/null && [ -z "${QMAKE:-}" ]; then
    [ -x /usr/lib64/qt6/bin/qmake ] && export QMAKE=/usr/lib64/qt6/bin/qmake
fi

cargo build --release
install -Dm755 target/release/thorctl  "$HOME/.local/bin/thorctl"
install -Dm755 target/release/thor-gui "$HOME/.local/bin/thor-gui"
install -Dm644 dist/thor-gui.desktop   "$HOME/.local/share/applications/thor-gui.desktop"

# także przy aktualizacji (nowa wersja reguły obejmuje odbiornik 2.4 GHz)
if ! cmp -s dist/70-thor230.rules /etc/udev/rules.d/70-thor230.rules; then
    echo "Instaluję regułę udev (wymaga sudo)..."
    sudo install -m644 dist/70-thor230.rules /etc/udev/rules.d/70-thor230.rules
    sudo udevadm control --reload-rules && sudo udevadm trigger
fi
echo "Gotowe: thorctl i thor-gui w ~/.local/bin, skrót w menu: „Thor 230 – podświetlenie”."
