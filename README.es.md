<p align="center">
  <img src="brand/assets/readme-banner.svg" width="100%" alt="Curseta — Tus cursores, al píxel.">
</p>

<p align="center"><a href="README.md">English</a> · <strong>Español</strong> · <a href="https://sleepyyhctrr.github.io/curseta/es/">Web</a></p>

> [!WARNING]
> **Prealfa.** Curseta es un prototipo muy temprano. Faltan muchas cosas, cualquier cosa puede cambiar (también el nombre) y todavía no hay descargas.
> El botón **Usar este pack** cambia los cursores reales de Windows. Guarda los que tenías para poder volver, pero lo ha probado muy poca gente. No confíes aún en él.

Curseta reúne en un sitio los packs de cursores que ya te gustan: trae la descarga, mira los 17 cursores en movimiento, pruébalos dentro de la ventana y póntelos con un clic. Gratis, de código abierto y nativa en Rust: sin WebView, sin cuenta, sin telemetría y sin nada en segundo plano.

![Un pack en Curseta](docs/images/library.png)

![Probar los cursores dentro de la ventana](docs/images/try.png)

Los cursores de estas imágenes son conceptos propios. **Curseta no incluye packs de otras personas**: enlaza a sus autores y muestra su licencia.

## Qué funciona

- Abre `.zip`, `.tar.gz`, `.tar.xz`, `.tar.bz2` y carpetas, con `.cur`, `.ani`, `install.inf` y temas XCursor de Linux.
- Enseña los 17 cursores de Windows con su animación, sobre oscuro, claro o cuadrícula, y dónde hacen clic.
- Los prueba dentro de la ventana antes de tocar nada.
- Aplica un pack en Windows y devuelve exactamente lo que había, con historial.
- Español e inglés, y los cinco temas de la familia.

## Qué falta

- Instalador, descargas firmadas y actualizaciones.
- Cambiar los cursores en Linux y macOS. Allí la aplicación es solo un ensayo.
- Pruebas en un Windows 10 físico, con varias pantallas y con lector de pantalla.
- Quitar packs de la biblioteca, buscar y mezclar cursores de varios packs.
- Un editor. La página *Conceptos* es solo una idea.
- El nombre definitivo. **Curseta** es provisional.

## Compilar

Hace falta Rust; `rust-toolchain.toml` indica la versión.

    cargo run --release -p cursor-ui
    cargo test --workspace

En Linux, `cargo` necesita un enlazador de C. No hay que instalar nada más para compilar.

## Familia

Curseta es hermana de [Cromaleta](https://github.com/sleepyyhctrr/cromaleta), el editor de iconos de carpetas. Las dos son de Nirela y [comparten su aspecto](brand/SUITE.md).

[MIT](LICENSE) · [Material de terceros](THIRD_PARTY.md) · [Licencias de los packs conocidos](docs/PACKS.md)
