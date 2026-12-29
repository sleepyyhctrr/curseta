ARG RUST_VERSION
FROM rust:${RUST_VERSION}-slim-bookworm
RUN apt-get update && apt-get install -y --no-install-recommends \
    appstream binutils ca-certificates curl desktop-file-utils gcc libc6-dev \
    libdbus-1-dev libfontconfig1-dev libxkbcommon-dev liblzma-dev make pkg-config \
    python3 rpm squashfs-tools \
    && rm -rf /var/lib/apt/lists/*
