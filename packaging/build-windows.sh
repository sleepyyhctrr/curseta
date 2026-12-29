#!/usr/bin/env bash
set -euo pipefail

source_tree=$1
payload=$2
work=$(mktemp -d "${PUNTEROLA_WORK:-/dev/shm}/punterola-windows.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
mkdir "$work/source"
rsync -a --exclude=.git --exclude=/target --exclude=/packs "$source_tree/" "$work/source/"
cd "$work/source"

target=x86_64-pc-windows-gnu
export CARGO_TARGET_DIR="$work/target"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
export RUSTFLAGS=
cargo=$HOME/.local/bin/cargo-ram
[[ -x "$cargo" ]] || cargo=cargo
"$cargo" build --locked --release --target "$target" -p cursor-ui -p cursor-cli
install -m 755 "$CARGO_TARGET_DIR/$target/release/"{punterola-app,punterola}.exe "$payload/"
