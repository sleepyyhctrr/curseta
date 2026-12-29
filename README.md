<p align="center">
  <img src="brand/assets/readme-banner.svg" width="100%" alt="Punterola — Your cursors, to the pixel.">
</p>

<p align="center"><strong>English</strong> · <a href="README.es.md">Español</a> · <a href="https://sleepyyhctrr.github.io/punterola/">Website</a></p>

> [!WARNING]
> **Pre-alpha.** Punterola is an early prototype. Much is missing, anything can change and there is nothing to download yet.
> Its **Use this pack** button changes the real pointers of Windows. It keeps what you had so that you can go back, but few people have tried it. Do not rely on it yet.

Punterola puts the pointer packs you already like in one place: bring the download, see all 17 pointers moving, try them inside of the window and wear them with one click. Free, open source and native in Rust, with no WebView, no account, no telemetry and nothing left running.

![The library of Punterola](docs/images/library-en.png)

![The 17 pointers of a pack](docs/images/pack-en.png)

![Trying the pointers inside of the window](docs/images/try-en.png)

![37 open packs to discover](docs/images/discover-en.png)

The pointers in these pictures are our own concepts. **Punterola does not include packs made by others**: it links to their authors and shows their licence.

## What works

- Opens `.zip`, `.tar.gz`, `.tar.xz`, `.tar.bz2` and folders, with `.cur`, `.ani`, `install.inf` and Linux XCursor themes.
- Shows the 17 pointers with their animation, on dark, light or checker, and where they click.
- Tries them inside of the window before touching anything.
- Takes one pointer from another pack to make your own mixture, and every author keeps the credit.
- Applies a pack on Windows, GNOME and KDE and gives back exactly what there was, with a history. Cinnamon, MATE and Xfce are written but have only been tried with simulated programs.
- Changes the size of the pointer on GNOME, KDE, Cinnamon and MATE, and it can be undone. On Windows it leads to its Accessibility setting.
- Lets you put a name, an author and a licence on what you make.
- Lists 37 packs with their authors and licences, by style, to get them from their pages.
- Six themes, eight accents, Spanish and English, the keyboard, and no processor at rest.

## What is missing

- Installer, signed downloads and updates.
- Seeing it work on more computers. On Linux it has been tried with the real programs of GNOME and KDE, but not yet on a real desktop. On Windows, not on a physical Windows 10, on several screens or with a screen reader.
- Screen readers: the library behind the window does not support them yet.
- macOS. There, the application is only a rehearsal.
- A real editor. *Concepts* is only an idea.

## Build

You need Rust; `rust-toolchain.toml` says which version.

    cargo run --release -p cursor-ui
    cargo test --workspace

On Linux, `cargo` needs a C linker. Nothing else has to be installed to build it.

| Part | What it does |
|---|---|
| `crates/cursor-core` | Formats, packs, library, history. No interface and no calls to the system |
| `crates/cursor-windows` | The pointers of the current user in the registry |
| `crates/cursor-linux` | The theme of the current user in GNOME, Cinnamon, MATE, KDE and plain sessions |
| `crates/cursor-cli` | `punterola`: inspect, import, rehearse and measure |
| `crates/cursor-ui` | The application, in [Iced](https://iced.rs) |

## Family

Punterola is a sister of [Cromaleta](https://github.com/sleepyyhctrr/cromaleta), the folder icon editor. Both are made by Nirela and [share their look](brand/SUITE.md).

[MIT](LICENSE) · [Third-party material](THIRD_PARTY.md) · [Licences of known packs](docs/PACKS.md)
