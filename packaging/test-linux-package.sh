#!/usr/bin/env bash
# Se ejecuta dentro de un contenedor limpio; lo lanza test-linux.sh.
set -euo pipefail
export LC_ALL=C DEBIAN_FRONTEND=noninteractive

kind=$1
desktop_libs=(libfontconfig1 libxkbcommon-x11-0 libwayland-client0 libx11-6 libx11-xcb1 libxcursor1 libxi6 libxrandr2)
root=/
case "$kind" in
    deb)
        apt-get update -qq
        apt-get install -y -qq --no-install-recommends /dist/*.deb
        ;;
    rpm)
        dnf install -y -q --setopt=install_weak_deps=False diffutils findutils gawk
        dnf install -y -q --setopt=install_weak_deps=False /dist/*.rpm
        ;;
    appimage | tar)
        # Usan las bibliotecas del escritorio, que aquí hay que poner a mano.
        apt-get update -qq
        apt-get install -y -qq --no-install-recommends "${desktop_libs[@]}"
        root=/opt/punterola
        mkdir "$root"
        if [[ "$kind" == tar ]]; then
            tar -xzf /dist/*.tar.gz -C "$root"
        else
            cp /dist/*.AppImage /tmp/app.AppImage
            chmod +x /tmp/app.AppImage
            (cd /tmp && ./app.AppImage --appimage-extract > /dev/null)
            cp -a /tmp/squashfs-root/. "$root/"
        fi
        ;;
    *) echo "Tipo desconocido: $kind" >&2; exit 2 ;;
esac
root=${root%/}
app=$root/usr/bin/punterola-app
start=$app
[[ "$kind" != appimage ]] || start=$root/AppRun

diff -r /packs "$root/usr/share/punterola/packs"
"$root/usr/bin/punterola" --help > /dev/null
if ldd "$app" "$root/usr/bin/punterola" | grep 'not found'; then exit 1; fi

# Las bibliotecas que había antes de instalar el servidor gráfico de la prueba.
libraries() { find /usr -name '*.so*' ! -type d -printf '%f\n' | sed 's/\.so.*//' | sort -u; }
libraries > /tmp/before
if [[ "$kind" == rpm ]]; then
    dnf install -y -q --setopt=install_weak_deps=False xorg-x11-server-Xvfb xwininfo
else
    apt-get install -y -qq --no-install-recommends xvfb x11-utils
fi

export DISPLAY=:99 HOME=/tmp/home XDG_DATA_HOME=/tmp/home/data
mkdir -p "$HOME"
Xvfb :99 -screen 0 1280x900x24 -nolisten tcp > /tmp/xvfb.log 2>&1 &
for _ in {1..50}; do
    xwininfo -root > /dev/null 2>&1 && break
    sleep 0.2
done
xwininfo -root > /dev/null

"$start" > /tmp/app.log 2>&1 &
pid=$!
trap 'cat /tmp/app.log' ERR
window=
for _ in {1..60}; do
    kill -0 "$pid"
    if xwininfo -root -tree | grep '"Punterola"'; then window=yes; break; fi
    sleep 0.5
done
[[ -n "$window" ]]
sleep 5
kill -0 "$pid"

# Lo que ha cargado y no estaba antes es una dependencia sin declarar.
awk '$6 ~ /\.so/ {print $6}' "/proc/$pid/maps" | sed 's|.*/||; s/\.so.*//' | sort -u > /tmp/loaded
undeclared=$(comm -13 /tmp/before /tmp/loaded)
[[ -z "$undeclared" ]] || { echo "Dependencias sin declarar: $undeclared" >&2; exit 1; }
kill "$pid"
wait "$pid" || true

case "$kind" in
    deb) apt-get purge -y -qq punterola ;;
    rpm) dnf remove -y -q punterola ;;
esac
if [[ "$kind" == deb || "$kind" == rpm ]]; then
    [[ ! -e "$app" && ! -e /usr/share/punterola ]]
fi
echo "Correcto: $kind"
