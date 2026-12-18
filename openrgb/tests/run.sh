#!/usr/bin/env bash
# Kompiluje kontroler OpenRGB z atrapą hidapi i porównuje ramki z nagraniami USB
# (wektory brane z thor-core/src/tests.rs, żeby oba źródła nie mogły się rozjechać).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$here/../.."
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
python3 - "$root/thor-core/src/tests.rs" > "$out/vectors.h" <<'PY'
import re, sys
s = open(sys.argv[1], encoding="utf-8").read()
for n in ["RED_GET", "RED_04", "PK_A_GET", "PK_A_04", "PK_A_06", "MULTI_GET", "MULTI_04"]:
    v = re.search(r'const %s: &str = "([0-9a-f]*)"' % n, s).group(1)
    print('static const char* %s = "%s";' % (n, v))
PY
"${CXX:-c++}" -std=c++17 -Wall -Wextra -Werror \
    -I"$out" -I"$here/stubs" -I"$root/openrgb/Controllers/GenesisThor230Controller" \
    "$here/test_protocol.cpp" "$root/openrgb/Controllers/GenesisThor230Controller/GenesisThor230Controller.cpp" \
    -o "$out/test"
"$out/test"
