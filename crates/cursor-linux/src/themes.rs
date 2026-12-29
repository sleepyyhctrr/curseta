//! Where the themes of the packs go, and which state of the desktop wears each one.

use std::path::{Path, PathBuf};

use cursor_core::library::Installed;
use cursor_core::linux_theme::Theme;
use cursor_core::system::{State, Value};
use cursor_core::{Error, Result};

use crate::setting::{self, DEFAULT_NAME, KDE_NAME};
use crate::{Desktop, Surroundings, refused};

/// Inside of each theme that Curseta made, with the folder of its pack: what is not ours is never written over.
const MARK: &str = ".curseta";
/// Themes to inherit from, for the pointers that a pack does not bring. KDE prefers its own.
const PARENTS: [&str; 7] = [
    "Adwaita",
    "breeze_cursors",
    "Yaru",
    "DMZ-White",
    "DMZ-Black",
    "whiteglass",
    "Bluecurve",
];

/// The folders where libXcursor looks for themes: `XCURSOR_PATH`, or by default `~/.local/share/icons`,
/// `~/.icons` and those of the computer. It does not read `XDG_DATA_HOME`.
/// See `XCURSORPATH` in <https://gitlab.freedesktop.org/xorg/lib/libxcursor/-/blob/master/src/library.c>.
fn search_path(around: &Surroundings) -> Vec<PathBuf> {
    match &around.xcursor_path {
        Some(path) => path
            .split(':')
            .filter(|p| !p.is_empty())
            .map(|p| match p.strip_prefix('~') {
                Some(rest) => around.home.join(rest.trim_start_matches('/')),
                None => PathBuf::from(p),
            })
            .collect(),
        None => [
            around.home.join(".local/share/icons"),
            around.home.join(".icons"),
        ]
        .into_iter()
        .chain(around.system_icons.iter().cloned())
        .collect(),
    }
}

/// The folder of the user where a new theme is found by the programs.
fn icons_folder(around: &Surroundings) -> Result<PathBuf> {
    if around.xcursor_path.is_some() {
        return search_path(around)
            .into_iter()
            .find(|p| p.starts_with(&around.home))
            .ok_or_else(|| refused("XCURSOR_PATH has no folder of this user"));
    }
    let usual = around.home.join(".local/share");
    // With the data somewhere else, Wayland programs look there and not in `~/.local/share`. All read `~/.icons`.
    Ok(match &around.data_home {
        Some(data) if *data != usual => around.home.join(".icons"),
        _ => usual.join("icons"),
    })
}

/// Whether `~/.icons/default` is the first `default` theme that is found.
pub(crate) fn default_is_read(around: &Surroundings) -> Result<()> {
    let ours = around.home.join(".icons");
    setting::default_file(around)?;
    for folder in search_path(around) {
        let theme = folder.join("default");
        // Pointers of its own win over what it inherits.
        if theme.join("cursors").exists() || folder != ours && theme.join("index.theme").exists() {
            return Err(refused(format!(
                "{} comes before what Curseta can change",
                theme.display()
            )));
        }
        if folder == ours {
            return Ok(());
        }
    }
    Err(refused("XCURSOR_PATH does not look in ~/.icons"))
}

#[derive(Clone, Debug)]
pub struct Wardrobe {
    around: Surroundings,
    desktop: Desktop,
}

impl Wardrobe {
    pub(crate) fn new(around: Surroundings, desktop: Desktop) -> Self {
        Self { around, desktop }
    }

    /// The state that wears a pack. With `install`, its theme is also made, which is only for when the user
    /// asks to wear it. Without it nothing is written, to see what is being worn.
    pub fn dress(&self, pack: &Installed, install: bool) -> Result<State> {
        let pack_name = pack
            .folder
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| Error::Pack("it is not in a library".into()))?;
        let id = self.id(pack_name)?;
        if install {
            if self.desktop == Desktop::Default {
                default_is_read(&self.around)?;
            }
            self.install(pack, pack_name, &icons_folder(&self.around)?.join(&id))?;
        }
        let (name, value) = match self.desktop {
            Desktop::Gsettings(schema) => (setting::gsettings_name(schema), id),
            Desktop::Kde => (KDE_NAME.to_owned(), id),
            Desktop::Default => (
                DEFAULT_NAME.to_owned(),
                format!("[Icon Theme]\n# Written by Curseta.\nInherits={id}\n"),
            ),
        };
        Ok(State::from([(name, Value::Text(value))]))
    }

    /// The name of the theme of a pack: the first one that nobody else has. It has no spaces nor commas,
    /// because `Inherits` would cut it there.
    fn id(&self, pack_name: &str) -> Result<String> {
        let plain: String = pack_name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let folders = search_path(&self.around);
        let free = |id: &String| {
            folders
                .iter()
                .map(|f| f.join(id))
                .chain(icons_folder(&self.around).map(|f| f.join(id)))
                .all(|theme| theme.symlink_metadata().is_err() || is_ours(&theme, pack_name))
        };
        (1..10)
            .map(|n| match n {
                1 => format!("curseta-{plain}"),
                n => format!("curseta-{plain}-{n}"),
            })
            .find(free)
            .ok_or_else(|| refused("there are other themes with all the names for this pack"))
    }

    fn install(&self, pack: &Installed, pack_name: &str, folder: &Path) -> Result<()> {
        if is_ours(folder, pack_name) {
            return Ok(());
        }
        let folders = search_path(&self.around);
        let own = (self.desktop == Desktop::Kde).then_some("breeze_cursors");
        let parent = own
            .into_iter()
            .chain(PARENTS)
            .find(|p| folders.iter().any(|f| f.join(p).join("cursors").is_dir()));
        Theme::of(pack, parent)?.write_new(folder)?;
        // Last, so that a theme left in the middle is not taken as ready.
        let mark = folder.join(MARK);
        std::fs::write(&mark, pack_name).map_err(|source| {
            let _ = std::fs::remove_dir_all(folder);
            Error::Io { path: mark, source }
        })
    }
}

fn is_ours(theme: &Path, pack_name: &str) -> bool {
    !theme.is_symlink() && std::fs::read(theme.join(MARK)).is_ok_and(|m| m == pack_name.as_bytes())
}
