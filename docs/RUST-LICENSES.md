# Rust dependency licences

[Read the generated Rust dependency licences](../crates/cursor-ui/assets/RUST-LICENSES.md).
Punterola includes the same file in the application and can copy it from Settings.

Regenerate the file with `python3 scripts/rust-licenses.py` from the repository root.
Cargo must have the locked source packages for Windows and Linux in its local cache.
The generator runs offline and reports packages for which it cannot find licence text.
