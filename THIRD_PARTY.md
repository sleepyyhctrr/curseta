# Material de terceros

- **Fluent System Icons**, Microsoft, MIT. Dibujos de `CromaletaIcons.ttf`. Avisos: `crates/cursor-ui/assets/Fluent-LICENSE.txt` y `Fluent-NOTICE.txt`.
- **Selawik**, Microsoft, SIL Open Font License 1.1. Base de Cromaleta Sans. Licencia: `crates/cursor-ui/assets/Selawik-LICENSE.txt`.
- Las licencias de las bibliotecas de Rust de la aplicación y la CLI están en [RUST-LICENSES.md](crates/cursor-ui/assets/RUST-LICENSES.md). Se generan con `python3 scripts/rust-licenses.py` desde la caché local de Cargo en Fedora, con ambas plataformas ya preparadas. Incluye el archivo generado junto a los avisos de fuentes e iconos al distribuir.
- **iced_tiny_skia 0.14.1**, Héctor Ramón Jiménez y colaboradores de Iced, MIT. Copia con cambios en `vendor/iced_tiny_skia`, marcados con `PUNTEROLA`. Motivo y cómo retirarla: `docs/upstream/iced-tiny-skia-partial-present.md`.

Los paquetes de Punterola incluyen la colección de cursores en `packs/`. Cada tema conserva su licencia y sus créditos en `packs/licenses/` y `packs/NOTICE`. Cada archivo de tema lleva también su licencia y su aviso. Las fuentes y revisiones están fijadas en [presets/packs.json](presets/packs.json). Para generar o distribuir la colección, véase [docs/PACKS.md](docs/PACKS.md).
