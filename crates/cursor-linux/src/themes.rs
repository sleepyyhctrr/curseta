//! Where the themes of the packs go, and which state of the desktop wears each one.

use std::path::{Path, PathBuf};

use cursor_core::library::Installed;
use cursor_core::linux_theme::Theme;
use cursor_core::system::{State, Value};
use cursor_core::{Error, Result, Role};

use crate::setting::{self, DEFAULT_NAME, KDE_NAME};
use crate::{Desktop, Surroundings, refused};

/// Inside of each theme that Punterola made, with the folder of its pack: what is not ours is never written over.
const MARK: &str = ".punterola";
/// The same, from when the application was called Curseta. The history may still lead to those themes.
const OLD_MARK: &str = ".curseta";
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
                "{} comes before what Punterola can change",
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

    /// The setting used by this desktop, including when it has no Punterola theme installed.
    pub fn theme_setting(&self) -> String {
        match self.desktop {
            Desktop::Gsettings(schema) => setting::gsettings_name(schema),
            Desktop::Kde => KDE_NAME.to_owned(),
            Desktop::Xfce => setting::XFCE_NAME.to_owned(),
            Desktop::Default => DEFAULT_NAME.to_owned(),
        }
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
        let value = if self.desktop == Desktop::Default {
            format!("[Icon Theme]\n# Written by Punterola.\nInherits={id}\n")
        } else {
            id
        };
        Ok(State::from([(self.theme_setting(), Value::Text(value))]))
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
                1 => format!("punterola-{plain}"),
                n => format!("punterola-{plain}-{n}"),
            })
            .find(free)
            .ok_or_else(|| refused("there are other themes with all the names for this pack"))
    }

    fn install(&self, pack: &Installed, pack_name: &str, folder: &Path) -> Result<()> {
        if is_ours(folder, pack_name) {
            pack.pointers()?;
            check_managed(folder, pack.files.keys().copied())?;
            if marker(folder).is_some_and(|mark| mark.lines().count() == 1) {
                cursor_core::history::write_whole(
                    &folder.join(MARK),
                    manifest(pack, pack_name).as_bytes(),
                )?;
            }
            return Ok(());
        }
        let folders = search_path(&self.around);
        let own = (self.desktop == Desktop::Kde).then_some("breeze_cursors");
        let parent = own
            .into_iter()
            .chain(PARENTS)
            .find(|p| folders.iter().any(|f| f.join(p).join("cursors").is_dir()));
        let parent_folder = icons_folder(&self.around)?;
        std::fs::create_dir_all(&parent_folder).map_err(|source| Error::Io {
            path: parent_folder.clone(),
            source,
        })?;
        let staging = cursor_core::Staging::new(&parent_folder)?;
        Theme::of(pack, parent)?.write_staged(&staging)?;
        let mark = staging.path().join(MARK);
        std::fs::write(&mark, manifest(pack, pack_name))
            .map_err(|source| Error::Io { path: mark, source })?;
        match staging.publish(folder) {
            Err(_) if is_ours(folder, pack_name) => {
                check_managed(folder, pack.files.keys().copied())
            }
            result => result,
        }
    }
}

fn manifest(pack: &Installed, pack_name: &str) -> String {
    let roles = pack
        .files
        .keys()
        .filter(|r| !cursor_core::linux_theme::names(**r).is_empty())
        .map(|r| r.name())
        .collect::<Vec<_>>()
        .join("\n");
    format!("{pack_name}\n{roles}")
}

fn is_ours(theme: &Path, pack_name: &str) -> bool {
    marker(theme).is_some_and(|m| m.lines().next() == Some(pack_name))
}

fn marker(theme: &Path) -> Option<String> {
    if !theme.symlink_metadata().ok()?.is_dir() {
        return None;
    }
    let mark = [MARK, OLD_MARK]
        .iter()
        .find_map(|name| cursor_core::read_limited(&theme.join(name), 4096).ok())?;
    String::from_utf8(mark).ok()
}

fn check_managed(theme: &Path, roles: impl Iterator<Item = Role>) -> Result<()> {
    let index = theme.join("index.theme");
    if !index.symlink_metadata().is_ok_and(|meta| meta.is_file()) {
        return Err(Error::MissingResource(index));
    }
    let cursors = theme.join("cursors");
    if !cursors.symlink_metadata().is_ok_and(|meta| meta.is_dir()) {
        return Err(Error::MissingResource(cursors));
    }
    for role in roles {
        if let Some((primary, aliases)) = cursor_core::linux_theme::names(role).split_first() {
            let path = cursors.join(primary);
            if !path.symlink_metadata().is_ok_and(|meta| meta.is_file()) {
                return Err(Error::MissingResource(path));
            }
            for alias in aliases {
                let path = cursors.join(alias);
                if std::fs::read_link(&path).ok().as_deref() != Some(Path::new(primary)) {
                    return Err(Error::MissingResource(path));
                }
            }
        }
    }
    if !has_cursor(&cursors) {
        return Err(Error::MissingResource(cursors));
    }
    Ok(())
}

pub(crate) fn check_setting(
    around: &Surroundings,
    setting: setting::Setting,
    text: &str,
) -> Result<()> {
    let names = match setting {
        setting::Setting::Default => inherited(text).unwrap_or_default(),
        _ => text,
    };
    check_themes(around, &search_path(around), names, 0)
}

pub(crate) fn wears_legacy(
    around: &Surroundings,
    pack: &Installed,
    current: &State,
    expected: &State,
) -> bool {
    let Some(key) = expected.keys().next() else {
        return false;
    };
    let Some(Value::Text(value)) = current.get(key) else {
        return false;
    };
    let name = if key == DEFAULT_NAME {
        inherited(value).unwrap_or_default()
    } else {
        value
    };
    if !name.starts_with("curseta-") || name.contains('/') {
        return false;
    }
    let Some(pack_name) = pack.folder.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    search_path(around)
        .iter()
        .map(|path| path.join(name))
        .find(|theme| theme.is_dir())
        .is_some_and(|theme| is_ours(&theme, pack_name))
}

fn inherited(index: &str) -> Option<&str> {
    index.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        (key.trim() == "Inherits").then(|| value.trim())
    })
}

fn check_themes(
    around: &Surroundings,
    folders: &[PathBuf],
    names: &str,
    depth: usize,
) -> Result<()> {
    if names.trim().is_empty() {
        return Ok(());
    }
    let missing = || Error::MissingResource(PathBuf::from(names));
    if depth >= 8 {
        return Err(missing());
    }
    let mut error = missing();
    for name in names
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
    {
        if name.contains('/') || matches!(name, "." | "..") {
            continue;
        }
        let theme = folders
            .iter()
            .map(|folder| folder.join(name))
            .find(|path| path.is_dir());
        if let Some(theme) = theme {
            match check_theme(around, folders, &theme, name, depth) {
                Ok(()) => return Ok(()),
                Err(problem) => error = problem,
            }
        }
    }
    Err(error)
}

fn check_theme(
    around: &Surroundings,
    folders: &[PathBuf],
    theme: &Path,
    name: &str,
    depth: usize,
) -> Result<()> {
    let cursors = theme.join("cursors");
    let index = theme.join("index.theme");
    if name.starts_with("punterola-") || name.starts_with("curseta-") {
        let mark = marker(theme).ok_or_else(|| Error::MissingResource(theme.join(MARK)))?;
        let mut lines = mark.lines();
        let pack_name = lines
            .next()
            .filter(|name| Path::new(name).file_name() == Some(std::ffi::OsStr::new(name)))
            .ok_or_else(|| Error::MissingResource(theme.join(MARK)))?;
        let roles = lines
            .map(Role::from_name)
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| Error::MissingResource(theme.join(MARK)))?;
        if roles.is_empty() {
            // Older themes recorded only the folder name. The library still keeps removed cards.
            let data = around
                .data_home
                .clone()
                .unwrap_or_else(|| around.home.join(".local/share"));
            let roots = if name.starts_with("curseta-") {
                ["Curseta", "Punterola"]
            } else {
                ["Punterola", "Curseta"]
            };
            let [first, second] = roots.map(|root| data.join(root).join("packs").join(pack_name));
            let pack = match Installed::read_saved(&first) {
                Err(Error::MissingResource(_)) if second.symlink_metadata().is_ok() => {
                    Installed::read_saved(&second)?
                }
                result => result?,
            };
            check_managed(theme, pack.files.keys().copied())?;
        } else {
            check_managed(theme, roles.into_iter())?;
        }
        let bytes = cursor_core::read_limited(&index, 64 * 1024)?;
        return match inherited(&String::from_utf8_lossy(&bytes)) {
            Some(parent) => check_themes(around, folders, parent, depth + 1),
            None => Ok(()),
        };
    }
    if has_cursor(&cursors) {
        return Ok(());
    }
    require_file(index.clone())?;
    if let Some(parent) = std::fs::read_to_string(index)
        .ok()
        .as_deref()
        .and_then(inherited)
        .filter(|parent| !parent.is_empty())
    {
        return check_themes(around, folders, parent, depth + 1);
    }
    Err(Error::MissingResource(cursors))
}

fn has_cursor(folder: &Path) -> bool {
    std::fs::read_dir(folder)
        .is_ok_and(|entries| entries.flatten().any(|entry| entry.path().is_file()))
}

fn require_file(path: PathBuf) -> Result<()> {
    if path.is_file() {
        Ok(())
    } else {
        Err(Error::MissingResource(path))
    }
}
