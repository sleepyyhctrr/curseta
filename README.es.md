<p align="center">
  <img src="brand/assets/readme-banner.svg" width="100%" alt="Punterola — Tus cursores, al píxel.">
</p>

<p align="center"><a href="README.md">English</a> · <strong>Español</strong> · <a href="https://sleepyyhctrr.github.io/punterola/es/">Web</a></p>

> [!WARNING]
> **Prealfa.** Punterola es un prototipo muy temprano. Faltan muchas cosas, cualquier cosa puede cambiar y todavía no hay descargas.
> El botón **Usar este pack** cambia los cursores reales de Windows. Guarda los que tenías para poder volver, pero lo ha probado muy poca gente. No confíes aún en él.

Punterola reúne en un sitio los packs de cursores que ya te gustan: trae la descarga, mira los 17 cursores en movimiento, pruébalos dentro de la ventana y póntelos con un clic. Gratis, de código abierto y nativa en Rust: sin WebView, sin cuenta, sin telemetría y sin nada en segundo plano.

![La biblioteca de Punterola](docs/images/library-es.png)

![Los 17 cursores de un pack](docs/images/pack-es.png)

![Probar los cursores dentro de la ventana](docs/images/try-es.png)

![37 packs abiertos por descubrir](docs/images/discover-es.png)

Los cursores de estas imágenes son conceptos propios. **Punterola no incluye packs de otras personas**: enlaza a sus autores y muestra su licencia.

## Qué funciona

- Abre `.zip`, `.tar.gz`, `.tar.xz`, `.tar.bz2` y carpetas, con `.cur`, `.ani`, `install.inf` y temas XCursor de Linux.
- Enseña los 17 cursores con su animación, sobre oscuro, claro o cuadrícula, y dónde hacen clic.
- Los prueba dentro de la ventana antes de tocar nada.
- Toma un cursor de otro pack para hacer tu mezcla, y cada autor conserva su crédito.
- Aplica un pack en Windows, GNOME y KDE y devuelve exactamente lo que había, con historial. Cinnamon, MATE y Xfce están escritos, pero solo se han probado con programas simulados.
- Cambia el tamaño del cursor en GNOME, KDE, Cinnamon y MATE, y se puede deshacer. En Windows lleva a su ajuste de Accesibilidad.
- Deja poner nombre, autor y licencia a lo que haces tú.
- Reúne 37 packs con su autor y su licencia, por estilos, para conseguirlos en su página.
- Seis temas, ocho acentos, español e inglés, teclado y nada de procesador en reposo.

## Qué falta

- Instalador, descargas firmadas y actualizaciones.
- Verla funcionar en más equipos. En Linux se ha probado con los programas auténticos de GNOME y KDE, pero no en un escritorio real. En Windows, no en un Windows 10 físico, ni con varias pantallas, ni con lector de pantalla.
- Lectores de pantalla: la biblioteca de la ventana aún no los admite.
- macOS. Allí la aplicación es solo un ensayo.
- Un editor de verdad. *Conceptos* es solo una idea.

## Compilar

Hace falta Rust; `rust-toolchain.toml` indica la versión.

    cargo run --release -p cursor-ui
    cargo test --workspace

En Linux, `cargo` necesita un enlazador de C. No hay que instalar nada más para compilar.

## Familia

Punterola es hermana de [Cromaleta](https://github.com/sleepyyhctrr/cromaleta), el editor de iconos de carpetas. Las dos son de Nirela y [comparten su aspecto](brand/SUITE.md).

[MIT](LICENSE) · [Material de terceros](THIRD_PARTY.md) · [Licencias de los packs conocidos](docs/PACKS.md)
