#!/bin/sh
# cargo-packager: before-each-package-command (patrz thor-gui/Cargo.toml).
# cargo-packager uruchamia go przed każdym formatem z bieżącym katalogiem thor-gui/
# i zmienną CARGO_PACKAGER_FORMAT. Coś robi tylko przed .dmg na macOS: wtedy pakiet
# "Thor 230.app" jest już gotowy, więc dokładamy do niego Qt (macdeployqt) i podpisujemy go
# (podpis ad-hoc, bez konta Apple Developer) - z tego pakietu powstaje potem obraz .dmg.
# Na pozostałych systemach Qt przygotowuje GitHub Actions przed uruchomieniem cargo-packager.
set -eu
[ "${CARGO_PACKAGER_FORMAT:-}" = "dmg" ] || exit 0
[ "$(uname -s)" = "Darwin" ] || exit 0

APP="../target/packages/Thor 230.app"
[ -d "$APP" ] || { echo "qt-deploy-hook: brak $APP" >&2; exit 1; }
if [ -d "$APP/Contents/Frameworks/QtCore.framework" ]; then
    echo "qt-deploy-hook: Qt jest już w pakiecie"
    exit 0
fi
macdeployqt "$APP" -qmldir=qml -always-overwrite
codesign --force --deep --sign - "$APP"
