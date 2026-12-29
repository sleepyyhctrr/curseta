<p align="center">
  <img src="brand/assets/readme-banner.svg" width="100%" alt="Punterola — Your cursors, to the pixel.">
</p>

<p align="center"><strong>English</strong> · <a href="README.es.md">Español</a> · <a href="https://sleepyyhctrr.github.io/punterola/">Website</a></p>

> [!WARNING]
> **Pre-alpha.** Punterola is an early prototype. Much is missing, anything can change and the packaged downloads are unsigned and not published yet (the owner decides when to publish them).
> Its **Use** button changes the real pointers of Windows or Linux. It saves what you had so that you can return in one click, but few people have tried it on everyday computers. Do not rely on it yet.

Open Punterola, see **18 cursor families (39 variants)** ready beside the app, hover to try them under your hand, wear one with a single click and return to your own with another. No searching, no zipping, no unpacking. Free, open source and native in Rust—with no WebView, no account, no telemetry and nothing left running.

![The library of Punterola](docs/images/library-en.png)

![The 17 pointers of a pack](docs/images/pack-en.png)

![Trying the pointers inside of the window](docs/images/try-en.png)

![Open packs to discover](docs/images/discover-en.png)

*The screenshots above are provisional and show earlier concept pointers; updated real-pack captures are shown on the website.*

## Included cursor families

Packages ship **18 cursor families (39 variants)** in a `packs/` folder beside the program, separated from the MIT-licensed app code so every pack keeps its own licence, author credit, source revision and full licence text (`packs/NOTICE` and `packs/licenses/`):

- **Minimal:** Bibata Modern, Bibata Original, Phinger, BreezeX, Vimix, XCursor Pro, Graphite, Mocu
- **Classic:** Capitaine
- **Colourful:** Catppuccin, Rosé Pine, Dracula, Nordzy, Everforest, Kanagawa, Layan
- **Pixel:** Retrosmart
- **Playful:** Banana

Packs whose licence is undetermined (such as Posy and Breeze) are excluded on purpose. The repository stores only the recipe ([`presets/packs.json`](presets/packs.json)) and the generator script ([`scripts/packs.py`](scripts/packs.py)); generated packs are bundled in the release packages.

## What works

- Shows **18 included cursor families** right at startup: hover any card to feel its cursors under your hand before touching your system, press **Use** to wear it, and **Return to my cursors** to restore exactly what you had—even if another program changed them in between. The return itself is recorded in **History** and can be undone.
- Still opens your own `.zip`, `.tar.gz`, `.tar.xz`, `.tar.bz2` and folders, with `.cur`, `.ani`, `install.inf` and Linux XCursor themes.
- Shows all 17 pointers with their animation, on dark, light or checker, and where they click.
- Lets you take one pointer from another pack to make your own mixture, keeping credit for every author.
- Changes the pointer size on GNOME, KDE, Cinnamon and MATE (with undo). On Windows it opens the Accessibility pointer setting.
- Lists 37 open packs by style with authors and licences in **Discover**.
- Six themes, eight accents, Spanish and English, full keyboard navigation and no CPU use at rest.

## Desktop support (Windows & Linux)

| System / desktop | Status | Known limits |
|---|---|---|
| **Windows x64** | Applies, updates live and undoes | Pre-alpha; unsigned (SmartScreen may warn). Not yet tested on physical Windows 10 or multi-monitor setups. |
| **GNOME** | Applies, updates live and undoes | Verified in headless container session (`gnome-shell 49`), not yet on a physical GPU. |
| **KDE Plasma (Wayland)** | Applies, updates live and undoes | Verified with `kwin_wayland 6.7`. Leaves an empty `kcminputrc` if none existed. Legacy X11 apps not verified outside full Plasma. |
| **Cinnamon & MATE** | Apply, update live and undo | Verified in X11 container sessions, not yet on physical hardware. |
| **Xfce** | Applies and updates live | Pointer size is not handled yet. With a fresh `HOME` (no theme set), undo writes an empty override instead of resetting. |
| **Other Linux desktops** | Applies on next login | New apps see the change; log out and back in to see it everywhere. |

**X11 window cache:** on X11 the desktop updates immediately, while Punterola's own window keeps the pointers it cached until reopened. If your session sets `XCURSOR_THEME`, Punterola disables **Use** and tells you why instead of claiming a change that did not happen.

## Packages (not published yet)

Packaging scripts live in `packaging/` and produce **unsigned** bundles with `packs/` included beside the program:

- **Windows x64:** per-user installer (`.exe`, no extra prompts) and portable `.zip` (`punterola-app.exe`). SmartScreen may warn because builds are unsigned (*More info* → *Run anyway*).
- **Linux x64** (**glibc 2.35 or newer**): `AppImage` (grant execute permission with `chmod +x`), `.deb`, `.rpm` and `.tar.gz`. AppImage and `.tar.gz` use your desktop's graphics libraries; `.deb` and `.rpm` declare them.

## What is missing

- Code signing, automatic updates and published downloads.
- Testing on everyday computers: physical Windows 10, multi-monitor setups and full Linux desktop sessions with physical GPUs.
- Screen readers: the UI library (Iced) does not support them yet.
- macOS. On macOS the app is only a rehearsal.
- A real cursor editor (*Concepts* is only an early idea).

## Build

You need Rust; `rust-toolchain.toml` says which version.

    cargo run --release -p cursor-ui
    cargo test --workspace

On Linux, `cargo` needs a C linker. To prepare the included `packs/` folder locally:

    python3 scripts/packs.py
    PUNTEROLA_TEST_PACKS="$PWD/packs" cargo test -p cursor-core --test collection

| Part | What it does |
|---|---|
| `crates/cursor-core` | Formats, packs, included collection, library, history. No interface and no system calls |
| `crates/cursor-windows` | The pointers of the current user in the registry |
| `crates/cursor-linux` | The theme and size of the current user in GNOME, Cinnamon, MATE, KDE, Xfce and plain sessions |
| `crates/cursor-cli` | `punterola`: inspect, import, convert, rehearse and measure |
| `crates/cursor-ui` | The application, in [Iced](https://iced.rs) |

## Family

Punterola is a sister of [Cromaleta](https://github.com/sleepyyhctrr/cromaleta), the folder icon editor. Both are made by Nirela and [share their look](brand/SUITE.md).

[MIT](LICENSE) · [Third-party material](THIRD_PARTY.md) · [Pack collection & licences](docs/PACKS.md)
