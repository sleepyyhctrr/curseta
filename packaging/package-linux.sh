#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 2 || $# -gt 3 ]]; then
    echo "Uso: bash $0 PACKS SALIDA [REVISIÓN_O_FUENTES]" >&2
    exit 2
fi
scripts=$(cd -- "$(dirname -- "$0")" && pwd)
source=${3:-HEAD}
[[ -f "$1/index.json" ]] || { echo "Falta packs/index.json: $1" >&2; exit 2; }
packs=$(realpath -- "$1")
[[ -d "$packs/licenses" ]] || { echo "Falta packs/licenses: $packs" >&2; exit 2; }
mkdir -p -- "$2"
out=$(realpath -- "$2")
work=$(mktemp -d "${PUNTEROLA_WORK:-/dev/shm}/punterola-linux.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
mkdir "$work/source" "$work/out" "$work/target" "$work/packs"
if [[ -f "$source/Cargo.toml" ]]; then
    rsync -a --exclude=.git --exclude=/target --exclude=/packs "$source/" "$work/source/"
else
    git -C "$scripts/.." archive "$source" | tar -xf - -C "$work/source"
fi
rsync -a --copy-links --chmod=D755,F644 "$packs/" "$work/packs/"
[[ -f "$work/packs/index.json" ]] || { echo "Falta packs/index.json al copiar: $packs" >&2; exit 2; }
rust=$(sed -nE 's/^channel = "([0-9.]+)"[[:space:]]*$/\1/p' "$work/source/rust-toolchain.toml")
[[ -n "$rust" ]] || { echo 'Falta la versión de Rust en rust-toolchain.toml' >&2; exit 2; }
image="punterola-packaging:$rust"
docker build --platform linux/amd64 --build-arg "RUST_VERSION=$rust" -t "$image" "$scripts"
docker run --rm --platform linux/amd64 --user "$(id -u):$(id -g)" \
    --mount "type=bind,src=$work,dst=/work" \
    --mount "type=bind,src=$scripts,dst=/packaging,readonly" \
    --mount "type=bind,src=$work/packs,dst=/packs,readonly" \
    -e HOME=/work -e CARGO_HOME=/work/cargo -e CARGO_TARGET_DIR=/work/target \
    -e CARGO_INCREMENTAL=0 -e CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" \
    "$image" bash /packaging/build-linux.sh
cp -p -- "$work/out/"* "$out/"
