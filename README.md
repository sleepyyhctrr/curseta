<p align="center">
  <img src="brand/assets/readme-banner.svg" width="100%" alt="Curseta — Your cursors, to the pixel.">
</p>

<p align="center"><strong>English</strong> · <a href="README.es.md">Español</a> · <a href="https://sleepyyhctrr.github.io/curseta/">Website</a></p>

> [!WARNING]
> **Pre-alpha.** Curseta is an early prototype. Much is missing, anything can change (the name too) and there is nothing to download yet.
> Its **Use this pack** button changes the real pointers of Windows. It keeps what you had so that you can go back, but few people have tried it. Do not rely on it yet.

Curseta puts the pointer packs you already like in one place: bring the download, see all 17 pointers moving, try them inside of the window and wear them with one click. Free, open source and native in Rust, with no WebView, no account, no telemetry and nothing left running.

![A pack in Curseta](docs/images/library.png)

![Trying the pointers inside of the window](docs/images/try.png)

The pointers in these pictures are our own concepts. **Curseta does not include packs made by others**: it links to their authors and shows their licence.

## What works

- Opens `.zip`, `.tar.gz`, `.tar.xz`, `.tar.bz2` and folders, with `.cur`, `.ani`, `install.inf` and Linux XCursor themes.
- Shows the 17 pointers of Windows with their animation, on dark, light or checker, and where they click.
- Tries them inside of the window before touching anything.
- Applies a pack on Windows and gives back exactly what there was, with a history.
- Spanish and English, and the five themes of the family.

## What is missing

- Installer, signed downloads and updates.
- Changing the pointers on Linux and macOS. There, the application is only a rehearsal.
- Tests on a physical Windows 10, on several screens and with a screen reader.
- Removing a pack from the library, searching, mixing pointers of several packs.
- An editor. The *Concepts* page is only an idea.
- A final name. **Curseta** is provisional.

## Build

You need Rust; `rust-toolchain.toml` says which version.

    cargo run --release -p cursor-ui
    cargo test --workspace

On Linux, `cargo` needs a C linker. Nothing else has to be installed to build it.

| Part | What it does |
|---|---|
| `crates/cursor-core` | Formats, packs, library, history. No interface and no calls to the system |
| `crates/cursor-windows` | The pointers of the current user in the registry |
| `crates/cursor-cli` | `curseta`: inspect, import, rehearse and measure |
| `crates/cursor-ui` | The application, in [Iced](https://iced.rs) |

## Family

Curseta is a sister of [Cromaleta](https://github.com/sleepyyhctrr/cromaleta), the folder icon editor. Both are made by Nirela and [share their look](brand/SUITE.md).

[MIT](LICENSE) · [Third-party material](THIRD_PARTY.md) · [Licences of known packs](docs/PACKS.md)
