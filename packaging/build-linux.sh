#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

cd /work/source
version=$(awk '/^\[workspace.package\]/{package=1; next} /^\[/{package=0} package && /^version[[:space:]]*=/{split($0,a,"\""); print a[2]; exit}' Cargo.toml)
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo 'Versión inválida en Cargo.toml' >&2; exit 2; }
cargo build --locked --release -p cursor-ui -p cursor-cli

stage=/work/root
share="$stage/usr/share"
pkg="Punterola-$version-linux-x64"
out=/work/out
id=io.github.sleepyyhctrr.punterola
install -d "$stage/usr/bin" "$share/punterola/packs" "$share/doc/punterola" \
    "$share/applications" "$share/metainfo" "$share/icons/hicolor/scalable/apps"
install -m 755 "$CARGO_TARGET_DIR/release/"{punterola-app,punterola} "$stage/usr/bin/"
install -m 644 LICENSE THIRD_PARTY.md crates/cursor-ui/assets/{RUST-LICENSES.md,Fluent-LICENSE.txt,Fluent-NOTICE.txt,Selawik-LICENSE.txt} "$share/doc/punterola/"
cp -rL /packs/. "$share/punterola/packs/"
chmod -R u+rwX,go+rX,go-w "$share/punterola/packs"
install -m 644 brand/assets/logo.svg "$share/icons/hicolor/scalable/apps/$id.svg"
install -m 644 "/packaging/linux/$id.desktop" "$share/applications/"
sed -e "s/@VERSION@/$version/g" -e "s/@DATE@/$(date -u +%F)/g" "/packaging/linux/$id.metainfo.xml.in" > "$share/metainfo/$id.metainfo.xml"
desktop-file-validate "$share/applications/$id.desktop"
appstreamcli validate --no-net "$share/metainfo/$id.metainfo.xml"

glibc_min() {
    readelf --version-info "$1" | sed -nE 's/.*Name: GLIBC_([0-9.]+) .*/\1/p' | sort -Vu | tail -n 1
}
{
    for name in punterola-app punterola; do
        floor=$(glibc_min "$stage/usr/bin/$name")
        [[ -n "$floor" ]]
        printf '%s: GLIBC_%s\n' "$name" "$floor"
    done
} > "$out/GLIBC-linux-x64.txt"
glibc=$(sed 's/.*GLIBC_//' "$out/GLIBC-linux-x64.txt" | sort -V | tail -n 1)
cat "$out/GLIBC-linux-x64.txt"

tar --sort=name --owner=0 --group=0 --numeric-owner -czf "$out/$pkg.tar.gz" -C "$stage" usr

mkdir "$stage/DEBIAN"
cat > "$stage/DEBIAN/control" <<EOF
Package: punterola
Version: $version
Architecture: amd64
Maintainer: Punterola contributors <sleepyyhctrr@users.noreply.github.com>
Depends: libc6 (>= $glibc), libgcc-s1, libfontconfig1, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxrandr2
Section: x11
Priority: optional
Homepage: https://github.com/sleepyyhctrr/punterola
Description: Browse and apply desktop cursor packs
 Choose a cursor pack for your desktop and undo the change from Punterola.
EOF
dpkg-deb --root-owner-group --build "$stage" "$out/$pkg.deb"
rm -r "$stage/DEBIAN"

licenses=$(python3 -c 'import json,sys; print(" AND ".join(sorted({"MIT", *(p["license"] for p in json.load(open(sys.argv[1]))["packs"])})))' /packs/index.json)
cat > /work/punterola.spec <<EOF
Name: punterola
Version: $version
Release: 1
Summary: Browse and apply desktop cursor packs
License: $licenses
URL: https://github.com/sleepyyhctrr/punterola
BuildArch: x86_64
Requires: fontconfig, libxkbcommon, libxkbcommon-x11, libwayland-client, libX11, libX11-xcb, libXcursor, libXi, libXrandr
%global debug_package %{nil}
%global __os_install_post %{nil}
%global _build_id_links none

%description
Choose a cursor pack for your desktop and undo the change from Punterola.

%install
mkdir -p "%{buildroot}"
cp -a "$stage/usr" "%{buildroot}/"

%files
/usr/bin/punterola
/usr/bin/punterola-app
/usr/share/applications/$id.desktop
/usr/share/metainfo/$id.metainfo.xml
/usr/share/icons/hicolor/scalable/apps/$id.svg
/usr/share/punterola
%doc /usr/share/doc/punterola/THIRD_PARTY.md
%license /usr/share/doc/punterola/LICENSE
%license /usr/share/doc/punterola/RUST-LICENSES.md
%license /usr/share/doc/punterola/Fluent-LICENSE.txt
%doc /usr/share/doc/punterola/Fluent-NOTICE.txt
%license /usr/share/doc/punterola/Selawik-LICENSE.txt
EOF
rpmbuild -bb --define '_topdir /work/rpm' /work/punterola.spec
install -m 644 "/work/rpm/RPMS/x86_64/punterola-$version-1.x86_64.rpm" "$out/$pkg.rpm"

# A Type 2 AppImage is the pinned runtime followed by the SquashFS filesystem.
runtime=/work/runtime-x86_64
curl -fsSL --retry 3 -o "$runtime" \
    https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64
printf '%s  %s\n' '2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d' "$runtime" | sha256sum -c -
install -m 755 /packaging/linux/AppRun "$stage/"
ln -s "usr/share/applications/$id.desktop" "$stage/$id.desktop"
ln -s "usr/share/icons/hicolor/scalable/apps/$id.svg" "$stage/$id.svg"
ln -s "$id.svg" "$stage/.DirIcon"
mksquashfs "$stage" /work/app.squashfs -noappend -all-root -no-xattrs -comp zstd -processors 2
cat "$runtime" /work/app.squashfs > "$out/$pkg.AppImage"
chmod 755 "$out/$pkg.AppImage"

cd "$out"
sha256sum "$pkg.AppImage" "$pkg.deb" "$pkg.rpm" "$pkg.tar.gz" GLIBC-linux-x64.txt > SHA256SUMS-linux-x64.txt
