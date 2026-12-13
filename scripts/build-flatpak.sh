#!/usr/bin/env bash
# Build from a clean checkout on Linux. Only committed files enter the archive.
set -euo pipefail
cd "$(dirname "$0")/.."
app=io.github.aguther.calculator
version=$(python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml", "rb"))["workspace"]["package"]["version"])')
name=calculator-$version
mkdir -p release .cache
work=$(mktemp -d "$PWD/.cache/flatpak-XXXXXXXX")
src=$work/$name
mkdir -p "$src/.cargo"
git archive HEAD Cargo.toml Cargo.lock crates assets web/icon-512.png LICENSE packaging/flatpak | tar -x -C "$src"
git rev-parse HEAD > "$src/revision"
sed -e "s/@VERSION@/$version/g" -e "s/@DATE@/$(date -u +%F)/g" \
    "packaging/flatpak/$app.metainfo.xml.in" > "$src/$app.metainfo.xml"
desktop-file-validate "$src/packaging/flatpak/$app.desktop"
appstreamcli validate --no-net "$src/$app.metainfo.xml"
(cd "$src" && cargo vendor --locked vendor > .cargo/config.toml)
python3 scripts/licenses.py > "$src/THIRD_PARTY_LICENSES.txt"
archive=$PWD/release/$name-source.tar.gz
tar -C "$work" -czf "$archive" "$name"
digest=$(sha256sum "$archive" | cut -d ' ' -f1)
sed -e "s/@VERSION@/$version/g" -e "s/@SHA256@/$digest/g" \
    "packaging/flatpak/$app.json.in" > "release/$app.json"
# Before publication the remote URL cannot resolve. Use the same verified bytes.
python3 - "release/$app.json" "$archive" "$work/$app.json" <<'PY'
import json, sys
from pathlib import Path
manifest, archive, local = map(Path, sys.argv[1:])
data = json.loads(manifest.read_text())
source = data["modules"][0]["sources"][0]
source.pop("url")
source["path"] = str(archive)
local.write_text(json.dumps(data))
PY
flatpak-builder --user --install-deps-from=flathub --repo="$work/repo" \
    --state-dir="$work/state" "$work/build" "$work/$app.json"
flatpak build-bundle --runtime-repo=https://flathub.org/repo/flathub.flatpakrepo \
    "$work/repo" "release/$name-linux-x64.flatpak" "$app" master
