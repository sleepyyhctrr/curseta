<p align="center">
  <img src="brand/assets/readme-banner.svg" width="100%" alt="Punterola — Tus cursores, al píxel.">
</p>

<p align="center"><a href="README.md">English</a> · <strong>Español</strong> · <a href="https://sleepyyhctrr.github.io/punterola/es/">Web</a></p>

> [!WARNING]
> **Prealfa.** Punterola es un prototipo temprano. Faltan muchas cosas, cualquier cosa puede cambiar y las descargas van sin firma.
> El botón **Usar** cambia los cursores reales de Windows o de Linux. Guarda los que tenías para poder volver en un clic, pero lo ha probado poca gente en equipos de uso diario. No confíes aún en él.

Abres Punterola, ves **32 familias de cursores (61 variantes)** ya incluidas junto al programa, pasas la mano para probarlas, te pones una con un clic y vuelves a las tuyas con otro. Sin buscar, sin descargar archivos comprimidos y sin descomprimir nada. Gratis, de código abierto y nativa en Rust: sin WebView, sin cuenta, sin telemetría y sin nada en segundo plano.

## Descargar

[**Versión 0.2.0**](https://github.com/sleepyyhctrr/punterola/releases/tag/v0.2.0), prealfa:

| | |
|---|---|
| **Windows x64** | [Instalador](https://github.com/sleepyyhctrr/punterola/releases/download/v0.2.0/Punterola-0.2.0-windows-x64-setup.exe) · [ZIP portátil](https://github.com/sleepyyhctrr/punterola/releases/download/v0.2.0/Punterola-0.2.0-windows-x64-portable.zip) |
| **Linux x64** | [AppImage](https://github.com/sleepyyhctrr/punterola/releases/download/v0.2.0/Punterola-0.2.0-linux-x64.AppImage) · [.deb](https://github.com/sleepyyhctrr/punterola/releases/download/v0.2.0/Punterola-0.2.0-linux-x64.deb) · [.rpm](https://github.com/sleepyyhctrr/punterola/releases/download/v0.2.0/Punterola-0.2.0-linux-x64.rpm) · [.tar.gz](https://github.com/sleepyyhctrr/punterola/releases/download/v0.2.0/Punterola-0.2.0-linux-x64.tar.gz) |

Las descargas no están firmadas. Puedes compararlas con [SHA256SUMS](https://github.com/sleepyyhctrr/punterola/releases/download/v0.2.0/SHA256SUMS).

![La galería de cursores incluidos](docs/images/library-es.png)

![Los 17 cursores de un pack](docs/images/pack-es.png)

![Un cursor probado con la mano sobre su tarjeta](docs/images/try-es.png)

![Un pack en uso y la vuelta a los tuyos](docs/images/used-es.png)

## Familias incluidas

Los paquetes incluyen **32 familias de cursores (61 variantes)** en la carpeta `packs/` junto al programa, separadas del código MIT para que cada pack conserve su propia licencia, autor, revisión de origen y texto completo (`packs/NOTICE` y `packs/licenses/`):

- **Sencillos:** Bibata Modern, Bibata Original, Phinger, BreezeX, Vimix, XCursor Pro, Graphite, Mocu, Simp1e, Qogir, Numix
- **Clásicos:** Capitaine, Notwaita, Hackneyed, DMZ, Adwaita, Yaru, Oxygen
- **De colores:** Catppuccin, Rosé Pine, Dracula, Nordzy, Everforest, Kanagawa, Layan, Oreo, Sweet, Colloid, Nordic
- **Píxel:** Retrosmart
- **Divertidos:** Banana, Comix

Los packs sin licencia clara para redistribuir (como Posy y Breeze) quedan fuera a propósito. El repositorio guarda solo la receta ([`presets/packs.json`](presets/packs.json)) y el guion que los genera ([`scripts/packs.py`](scripts/packs.py)); los packs generados van en los paquetes de distribución.

## Qué funciona

- Muestra **32 familias incluidas** nada más abrir: pasa la mano por cualquier tarjeta para probar sus cursores sin tocar el sistema, pulsa **Usar** para ponértelos y **Volver a mis cursores** para recuperar exactamente los tuyos, incluso si otro programa los cambió entre medias. La vuelta también queda en **Historial** y se puede deshacer.
- Sigue abriendo tus propios `.zip`, `.tar.gz`, `.tar.xz`, `.tar.bz2` y carpetas, con `.cur`, `.ani`, `install.inf` y temas XCursor de Linux.
- Enseña los 17 cursores con su animación, sobre oscuro, claro o cuadrícula, y dónde hacen clic.
- Deja tomar un cursor de otro pack para hacer tu mezcla, y cada autor conserva su crédito.
- Cambia el tamaño del cursor en GNOME, KDE, Cinnamon, MATE y Xfce (con deshacer). En Windows abre su ajuste de Accesibilidad.
- Seis temas, ocho acentos, trece idiomas, teclado completo y nada de procesador en reposo.

## Compatibilidad (Windows y Linux)

| Sistema / escritorio | Estado | Límites conocidos |
|---|---|---|
| **Windows x64** | Aplica, cambia en vivo y deshace | Prealfa; sin firmar (SmartScreen puede avisar). Pendiente de pruebas en Windows 10 físico y varios monitores. |
| **GNOME** | Aplica, cambia en vivo y deshace | Probado en contenedor (`gnome-shell 49`), aún sin GPU física. |
| **KDE Plasma (Wayland)** | Aplica, cambia en vivo y deshace | Probado con `kwin_wayland 6.7`. Deja un `kcminputrc` vacío si no existía. Apps X11 antiguas sin verificar fuera de Plasma completo. |
| **Cinnamon y MATE** | Aplican, cambian en vivo y deshacen | Probados en contenedor X11; aún sin equipo físico. |
| **Xfce** | Aplica, cambia en vivo y deshace | Probado en contenedor X11. Los programas ya abiertos pueden conservar el tamaño anterior hasta que los reabras. |
| **Otros escritorios Linux** | Al volver a entrar | Los programas nuevos lo ven al momento; cierra sesión y vuelve a entrar para verlo en todo. |

**Caché en X11:** en sesiones X11 el escritorio cambia al momento, pero la propia ventana de Punterola conserva los cursores que ya cargó hasta que la vuelves a abrir. Si tu sesión fija `XCURSOR_THEME`, Punterola apaga **Usar** y dice por qué en lugar de afirmar un cambio que no ocurrió.

## Paquetes

Los guiones de `packaging/` generan paquetes **sin firma** con `packs/` junto al programa:

- **Windows x64:** instalador por usuario (`.exe`, sin preguntas extra) y portátil `.zip` (`punterola-app.exe`). SmartScreen puede avisar al ir sin firmar (*Más información* → *Ejecutar de todas formas*).
- **Linux x64** (**glibc 2.35 o posterior**): `AppImage` (dale permiso de ejecución con `chmod +x`), `.deb`, `.rpm` y `.tar.gz`. AppImage y `.tar.gz` usan las bibliotecas gráficas del escritorio; `.deb` y `.rpm` las declaran.

## Qué falta

- Firma digital y actualizaciones automáticas.
- Verla funcionar en más equipos reales: Windows 10 físico, varios monitores y escritorios Linux completos con GPU física.
- Lectores de pantalla: la biblioteca gráfica (Iced) aún no los admite.
- macOS. Allí la aplicación es solo un ensayo.
- Un editor de cursores de verdad (*Conceptos* es solo una idea inicial).

## Compilar

Hace falta Rust; `rust-toolchain.toml` indica la versión.

    cargo run --release -p cursor-ui
    cargo test --workspace

En Linux, `cargo` necesita un enlazador de C. Para preparar la carpeta `packs/` en local:

    python3 scripts/packs.py
    PUNTEROLA_TEST_PACKS="$PWD/packs" cargo test -p cursor-core --test collection

## Familia

Punterola es hermana de [Cromaleta](https://github.com/sleepyyhctrr/cromaleta), el editor de iconos de carpetas. Las dos son de Nirela y [comparten su aspecto](brand/SUITE.md).

[MIT](LICENSE) · [Material de terceros](THIRD_PARTY.md) · [Colección y licencias de packs](docs/PACKS.md)
