#!/usr/bin/env python3
"""Build the packs shipped alongside Punterola from the pinned upstream recipe."""

import argparse
import hashlib
import io
from itertools import combinations
import json
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import stat
import struct
import subprocess
import sys
import tarfile
import tempfile
import urllib.request
import zipfile
import zlib

ROOT = Path(__file__).resolve().parents[1]
LIMIT = 16 * 1024 * 1024
DOWNLOAD_LIMIT = 128 * 1024 * 1024
TOTAL_LIMIT = 40_000_000
INDEX_FIELDS = (
    "id", "family", "variant", "author", "license", "page", "style", "swatch",
)
CHANGES = (
    "Converted to Windows CUR/ANI. Retained native 32, 48, 64 and 96 px where "
    "present, or all native sizes when none of those are present. "
    "Created a five-role gallery preview."
)


def digest(path):
    checksum = hashlib.sha256()
    with path.open("rb") as stream:
        while chunk := stream.read(1024 * 1024):
            checksum.update(chunk)
    return checksum.hexdigest()


def verified(asset, cache):
    url, expected = asset["url"], asset["sha256"]
    if not url.startswith("https://") or not re.fullmatch(r"[a-f0-9]{64}", expected):
        raise ValueError(f"Invalid pin for {url}")
    dest = cache / expected
    if dest.exists():
        if digest(dest) != expected:
            raise ValueError(f"SHA-256 mismatch for {url}: {dest}")
        return dest

    request = urllib.request.Request(url, headers={"User-Agent": "Punterola pack builder"})
    with tempfile.NamedTemporaryFile(dir=cache, delete=False) as stream:
        temp = Path(stream.name)
    try:
        with urllib.request.urlopen(request, timeout=60) as response, temp.open("wb") as stream:
            if not response.url.startswith("https://"):
                raise ValueError(f"Insecure redirect for {url}")
            remaining = DOWNLOAD_LIMIT
            while chunk := response.read(64 * 1024):
                remaining -= len(chunk)
                if remaining < 0:
                    raise ValueError(f"Download too large: {url}")
                stream.write(chunk)
        if digest(temp) != expected:
            raise ValueError(f"SHA-256 mismatch for {url}")
        temp.replace(dest)
    finally:
        temp.unlink(missing_ok=True)
    return dest


def cursor_member(name, prefix):
    path = PurePosixPath(name)
    if path.is_absolute() or "\\" in name or ":" in name or ".." in path.parts:
        return None
    if not path.is_relative_to(prefix):
        return None
    relative = path.relative_to(prefix)
    if len(relative.parts) == 1 and relative.suffix.lower() in {".cur", ".ani", ".inf"}:
        return relative
    if len(relative.parts) == 1 and relative.name in {"index.theme", "cursor.theme"}:
        return relative
    if len(relative.parts) == 2 and relative.parts[0] == "cursors":
        return relative
    return None


def extract_entries(entries, prefix, dest):
    """Write only selected cursor data. Tar/ZIP links become ordinary file copies."""
    files, aliases = {}, {}
    total = 0
    for name, size, target, read in entries:
        path = cursor_member(name, prefix)
        if path is None:
            continue
        if (not re.fullmatch(r"[a-zA-Z0-9_. +()#-]+", path.name)
                or path.name.endswith((".", " "))
                or re.fullmatch(r"(?i:con|prn|aux|nul|com[0-9]|lpt[0-9])",
                                path.name.split(".")[0].rstrip())):
            raise ValueError(f"Unsafe cursor filename: {name}")
        if len(files) + len(aliases) >= 4096 or path in files or path in aliases:
            raise ValueError(f"Too many or duplicate cursor entries: {name}")
        if target is not None:
            aliases[path] = target
        else:
            total += size
            if size > LIMIT or total > DOWNLOAD_LIMIT:
                raise ValueError(f"Cursor data too large: {name}")
            files[path] = read()

    for path in aliases:
        current, seen = path, set()
        while current in aliases and current not in seen:
            seen.add(current)
            target = aliases[current]
            if not re.fullmatch(r"[a-zA-Z0-9_. +()#-]+", target) or target in {".", ".."}:
                break
            current = current.with_name(target)
        if current in files:
            total += len(files[current])
            if total > DOWNLOAD_LIMIT:
                raise ValueError(f"Cursor links too large: {path}")
            files[path] = files[current]

    filenames = set()
    for path, data in files.items():
        name = path.as_posix().casefold()
        if name in filenames:
            raise ValueError(f"Case-insensitive cursor filename collision: {path}")
        filenames.add(name)
        output = dest / path
        output.parent.mkdir(exist_ok=True, parents=True)
        with output.open("xb") as stream:
            stream.write(data)


def deb_data_tar(asset):
    """Return the data.tar.* payload from a Debian .deb (ar archive) with size checks."""
    raw = asset.read_bytes()
    if len(raw) > DOWNLOAD_LIMIT or not raw.startswith(b"!<arch>\n"):
        raise ValueError(f"Invalid .deb archive: {asset.name}")
    pos = 8
    members = 0
    while pos + 60 <= len(raw):
        members += 1
        if members > 32:
            raise ValueError(f"Too many members in .deb: {asset.name}")
        header = raw[pos:pos + 60]
        if header[58:60] != b"`\n":
            raise ValueError(f"Corrupt ar header in .deb: {asset.name}")
        name = header[0:16].decode("ascii", errors="strict").strip().rstrip("/")
        size = int(header[48:58].decode("ascii", errors="strict").strip())
        pos += 60
        if size < 0 or pos + size > len(raw):
            raise ValueError(f"Invalid member size in .deb: {asset.name}")
        payload = raw[pos:pos + size]
        pos += size + (size & 1)
        if name.startswith("data.tar"):
            return payload
    raise ValueError(f"Missing data.tar in .deb: {asset.name}")


def apk_tar_streams(asset):
    """Decompress concatenated gzip tar streams from an Alpine .apk safely."""
    raw = asset.read_bytes()
    if len(raw) > DOWNLOAD_LIMIT:
        raise ValueError(f"Archive too large: {asset.name}")
    pos = 0
    total = 0
    streams = []
    while pos < len(raw):
        if len(streams) >= 8:
            raise ValueError(f"Too many streams in .apk: {asset.name}")
        decompressor = zlib.decompressobj(16 + zlib.MAX_WBITS)
        chunk = decompressor.decompress(raw[pos:], DOWNLOAD_LIMIT - total + 1)
        total += len(chunk)
        if total > DOWNLOAD_LIMIT or not decompressor.eof:
            raise ValueError(f"Decompressed .apk too large: {asset.name}")
        streams.append(chunk)
        consumed = len(raw) - pos - len(decompressor.unused_data)
        if consumed <= 0:
            raise ValueError(f"Corrupt gzip stream in .apk: {asset.name}")
        pos += consumed
    return streams


def tar_entries(archive):
    for member in archive:
        if member.isfile():
            yield member.name, member.size, None, lambda: archive.extractfile(member).read()
        elif member.issym():
            yield member.name, 0, member.linkname, None


def extract(asset, root, dest):
    prefix = PurePosixPath(root)
    with asset.open("rb") as stream:
        head = stream.read(8)
    if zipfile.is_zipfile(asset):
        with zipfile.ZipFile(asset) as archive:
            def entries():
                for member in archive.infolist():
                    mode = stat.S_IFMT(member.external_attr >> 16)
                    if member.is_dir() or mode not in {0, stat.S_IFREG, stat.S_IFLNK}:
                        continue
                    target = None
                    if mode == stat.S_IFLNK:
                        if member.file_size > 256 or cursor_member(member.filename, prefix) is None:
                            continue
                        target = archive.read(member).decode("utf-8")
                    yield member.filename, member.file_size, target, lambda: archive.read(member)
            extract_entries(entries(), prefix, dest)
    elif head == b"!<arch>\n":
        payload = deb_data_tar(asset)
        with tarfile.open(fileobj=io.BytesIO(payload), mode="r:*") as archive:
            extract_entries(tar_entries(archive), prefix, dest)
    else:
        with tarfile.open(asset, "r:*") as archive:
            extract_entries(tar_entries(archive), prefix, dest)
        # Alpine .apk archives concatenate gzip tar streams (signature, metadata, data).
        if head.startswith(b"\x1f\x8b") and not any(dest.iterdir()):
            streams = apk_tar_streams(asset)
            if len(streams) > 1:
                def entries():
                    for chunk in streams:
                        with tarfile.open(fileobj=io.BytesIO(chunk), mode="r:") as archive:
                            yield from tar_entries(archive)
                extract_entries(entries(), prefix, dest)


def png(rgba):
    width, height = 480, 96
    stride = width * 4
    if len(rgba) != stride * height:
        raise ValueError("Invalid FACES buffer from the CLI")

    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))

    # The Sub filter and RLE give compact, stable output with zlib and zlib-ng.
    rows = bytearray()
    for i in range(0, len(rgba), stride):
        row = rgba[i:i + stride]
        rows.extend(b"\1" + row[:4])
        rows.extend((right - left) & 255 for left, right in zip(row, row[4:]))
    compressor = zlib.compressobj(level=9, strategy=zlib.Z_RLE)
    compressed = compressor.compress(rows) + compressor.flush()
    header = struct.pack(">2I5B", width, height, 8, 6, 0, 0, 0)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header)
            + chunk(b"IDAT", compressed) + chunk(b"IEND", b""))


def write_archive(folder, output):
    with tarfile.open(output, "w:xz", format=tarfile.USTAR_FORMAT, preset=6) as archive:
        for path in sorted(folder.iterdir(), key=lambda entry: entry.name):
            if path.name == "faces.rgba":
                continue
            data = path.read_bytes()
            if len(data) > LIMIT:
                raise ValueError(f"Converted cursor too large: {path.name}")
            entry = tarfile.TarInfo(path.name)
            entry.size = len(data)
            archive.addfile(entry, io.BytesIO(data))
    if output.stat().st_size > LIMIT:
        raise ValueError(f"Converted archive too large: {output.name}")


def check_swatches(family):
    samples = []
    for variant in family["variants"]:
        swatch = variant["swatch"]
        if not re.fullmatch(r"#[a-fA-F0-9]{6}", swatch):
            raise ValueError(f'Invalid swatch for {variant["id"]}: {swatch}')
        samples.append((variant["id"], bytes.fromhex(swatch[1:])))
    for (first, a), (second, b) in combinations(samples, 2):
        if sum(abs(x - y) for x, y in zip(a, b)) < 24:
            raise ValueError(f"Swatches too similar: {first} and {second}")


def build(recipe, cli, cache, out, work):
    licenses = out / "licenses"
    licenses.mkdir()
    notice = ["Punterola · Included cursor packs", "", CHANGES, ""]
    index = {"format": 1, "packs": []}
    assets = {}
    seen = set()
    for family in recipe["families"]:
        check_swatches(family)
    for family in recipe["families"]:
        for asset in [*family["texts"], *(v["download"] for v in family["variants"])]:
            key = asset["url"], asset["sha256"]
            if key not in assets:
                assets[key] = verified(asset, cache)

    for family in recipe["families"]:
        license_path = licenses / f'{family["id"]}.txt'
        texts = []
        for asset in family["texts"]:
            texts.append(f'{asset["url"]}\n\n' + assets[asset["url"], asset["sha256"]]
                         .read_bytes().decode("utf-8-sig"))
        license_path.write_bytes("\n\n".join(texts).encode("utf-8"))

        for variant in family["variants"]:
            pack = family | variant
            name = pack["id"]
            if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", name) or name in seen:
                raise ValueError(f"Invalid or duplicate pack id: {name}")
            seen.add(name)
            download = pack["download"]
            src, converted = work / name / "src", work / name / "converted"
            src.mkdir(parents=True)
            extract(assets[download["url"], download["sha256"]], pack["root"], src)
            title = f'{pack["family"]} {pack["variant"]}'.rstrip()
            print(f"Converting {title}", flush=True)
            subprocess.run([*cli, "normalize-pack", str(src), str(license_path), str(converted)],
                           check=True)
            attribution = [
                title,
                f'Author: {pack["author"]}',
                f'Licence: {pack["license"]} ({license_path.relative_to(out).as_posix()})',
                f'Project: {pack["page"]}',
                f'Revision: {pack["revision"]}',
                f'Sources: {pack["sources"]}',
                f'Download: {download["url"]}',
            ]
            if "credits" in pack:
                attribution.append(f'Upstream credits: {pack["credits"]}')
            notice.extend([*attribution, ""])
            (converted / "NOTICE").write_bytes(("\n".join([
                *attribution[:2], f'Licence: {pack["license"]} (LICENSE)',
                *attribution[3:], "", CHANGES, "",
            ])).encode("utf-8"))
            archive = out / f"{name}.tar.xz"
            write_archive(converted, archive)
            (out / f"{name}.png").write_bytes(png((converted / "faces.rgba").read_bytes()))
            shutil.rmtree(src.parent)
            index["packs"].append({key: pack[key] for key in INDEX_FIELDS} | {
                "source": download["url"], "source_sha256": download["sha256"],
                "sha256": digest(archive),
            })
    (out / "index.json").write_bytes((json.dumps(index, ensure_ascii=False, indent=2)
                                     + "\n").encode("utf-8"))
    (out / "NOTICE").write_bytes(("\n".join(notice) + "\n").encode("utf-8"))
    size = sum(path.stat().st_size for path in out.rglob("*") if path.is_file())
    if size >= TOTAL_LIMIT:
        raise ValueError(f"Collection exceeds its size budget: {size:,} bytes")
    return len(seen), size


def publish(staged, output, backup):
    # Keep the last complete collection if a build or the final rename fails.
    if output.exists():
        if not output.is_dir() or (any(output.iterdir()) and not (output / "index.json").is_file()):
            raise ValueError(f"Output is not an empty folder or a generated collection: {output}")
        output.rename(backup)
    try:
        staged.rename(output)
    except OSError:
        if backup.exists() and not output.exists():
            backup.rename(output)
        raise


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, help="use a prebuilt punterola executable")
    parser.add_argument("--output", type=Path, default=ROOT / "packs")
    args = parser.parse_args()
    default_cache = Path(os.environ.get("LOCALAPPDATA", Path.home() / ".cache")) if os.name == "nt" else (
        Path(os.environ.get("XDG_CACHE_HOME", Path.home() / ".cache"))
    )
    cache = Path(os.environ.get("PUNTEROLA_PACKS_CACHE", default_cache / "punterola" / "packs"))
    cache = cache.resolve()
    if cache.is_relative_to(ROOT):
        raise ValueError("The download cache must be outside the repository")
    cache.mkdir(parents=True, exist_ok=True)
    recipe = json.loads((ROOT / "presets" / "packs.json").read_text(encoding="utf-8"))
    if recipe["format"] != 1:
        raise ValueError("Unknown pack recipe format")
    if args.cli:
        cli = [str(args.cli.resolve(strict=True))]
    else:
        cli = ["cargo", "run", "--quiet", "--locked", "-p", "cursor-cli", "--"]
    output = args.output.resolve()
    output.parent.mkdir(parents=True, exist_ok=True)
    os.chdir(ROOT)
    with (tempfile.TemporaryDirectory(prefix="punterola-sources-") as work,
          tempfile.TemporaryDirectory(prefix=".punterola-packs-", dir=output.parent) as temp):
        staged = Path(temp) / "packs"
        staged.mkdir()
        count, size = build(recipe, cli, cache, staged, Path(work))
        publish(staged, output, Path(temp) / "previous")
    print(f"{count} packs, {size:,} bytes")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, tarfile.TarError, zipfile.BadZipFile, subprocess.CalledProcessError) as error:
        sys.exit(f"packs: {error}")

