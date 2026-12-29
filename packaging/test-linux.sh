#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 4 ]]; then
    echo "Uso: bash $0 PACKS PAQUETES IMAGEN deb|rpm|appimage|tar" >&2
    exit 2
fi
scripts=$(cd -- "$(dirname -- "$0")" && pwd)
docker run --rm --init --platform linux/amd64 \
    --mount "type=bind,src=$(realpath -- "$1"),dst=/packs,readonly" \
    --mount "type=bind,src=$(realpath -- "$2"),dst=/dist,readonly" \
    --mount "type=bind,src=$scripts/test-linux-package.sh,dst=/test.sh,readonly" \
    "$3" bash /test.sh "$4"
