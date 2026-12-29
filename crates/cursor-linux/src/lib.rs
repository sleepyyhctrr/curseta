//! The pointers of Linux: the setting of the desktop of the current user that names a theme of pointers.
//! It needs no administrator and leaves nothing running.
#![cfg(target_os = "linux")]

mod program;
mod setting;
mod themes;

use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

use cursor_core::system::{PointerSystem, State, Value};
use cursor_core::{Error, Result};

use setting::Setting;
pub use themes::Wardrobe;

/// What the adapter is told about the computer. It comes from outside, so that the tests never see the real one.
#[derive(Clone, Debug)]
pub struct Surroundings {
    pub home: PathBuf,
    /// `XDG_CONFIG_HOME` and `XDG_DATA_HOME`.
    pub config_home: Option<PathBuf>,
    pub data_home: Option<PathBuf>,
    /// `XCURSOR_PATH` and `XCURSOR_THEME`.
    pub xcursor_path: Option<String>,
    pub xcursor_theme: Option<String>,
    /// `XDG_CURRENT_DESKTOP` and `KDE_SESSION_VERSION`.
    pub desktop: String,
    pub kde_version: Option<String>,
    /// Whether there is a screen to draw on.
    pub graphical: bool,
    /// `PATH`, where the programs of the desktop are looked for.
    pub path: OsString,
    /// Where the themes of the whole computer are.
    pub system_icons: Vec<PathBuf>,
    /// How long a program may take.
    pub patience: Duration,
}

impl Surroundings {
    pub fn of_this_process() -> Result<Self> {
        let text = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
        let folder = |name: &str| {
            std::env::var_os(name)
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
        };
        Ok(Self {
            home: folder("HOME").ok_or_else(|| refused("there is no home folder"))?,
            config_home: folder("XDG_CONFIG_HOME"),
            data_home: folder("XDG_DATA_HOME"),
            xcursor_path: text("XCURSOR_PATH"),
            xcursor_theme: text("XCURSOR_THEME"),
            desktop: text("XDG_CURRENT_DESKTOP").unwrap_or_default(),
            kde_version: text("KDE_SESSION_VERSION"),
            graphical: text("WAYLAND_DISPLAY")
                .or_else(|| text("DISPLAY"))
                .is_some(),
            path: std::env::var_os("PATH").unwrap_or_default(),
            // What libXcursor looks at after the folders of the user.
            system_icons: vec!["/usr/share/icons".into(), "/usr/share/pixmaps".into()],
            patience: Duration::from_secs(5),
        })
    }

    fn config(&self) -> PathBuf {
        self.config_home
            .clone()
            .unwrap_or_else(|| self.home.join(".config"))
    }
}

/// Where the chosen theme is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Desktop {
    /// GNOME and those that keep its way: the schema of `gsettings`.
    Gsettings(&'static str),
    Kde,
    Xfce,
    /// Any other session: the theme that libXcursor uses when nobody chooses one.
    Default,
}

impl Desktop {
    fn of(around: &Surroundings) -> Result<Self> {
        let has = |name: &str| {
            around
                .desktop
                .split(':')
                .any(|d| d.eq_ignore_ascii_case(name))
        };
        // Cinnamon and Budgie also say that they are GNOME, so the order matters.
        Ok(if has("KDE") {
            Self::Kde
        } else if has("X-Cinnamon") || has("Cinnamon") {
            Self::Gsettings(setting::CINNAMON)
        } else if has("MATE") {
            Self::Gsettings(setting::MATE)
        } else if has("XFCE") || has("X-XFCE") {
            Self::Xfce
        } else if has("GNOME") || has("Unity") || has("Budgie") || has("Pantheon") {
            Self::Gsettings(setting::GNOME)
        } else if !around.graphical {
            return Err(refused("there is no graphical desktop"));
        } else if around
            .xcursor_theme
            .as_deref()
            .is_some_and(|t| t != "default")
        {
            return Err(refused(
                "XCURSOR_THEME chooses the theme in this session, and it cannot be changed from here",
            ));
        } else {
            Self::Default
        })
    }
}

fn refused(words: impl Into<String>) -> Error {
    Error::System(words.into())
}

pub struct LinuxPointers {
    around: Surroundings,
    desktop: Desktop,
    /// KDE has to be told, and only when something of it was written.
    tell_kde: bool,
    xfce: setting::XfceCache,
}

impl LinuxPointers {
    /// Fails, without touching anything, when this desktop cannot be changed.
    pub fn new(around: Surroundings) -> Result<Self> {
        let desktop = Desktop::of(&around)?;
        match desktop {
            Desktop::Gsettings(schema) => setting::can_write_gsettings(&around, schema)?,
            Desktop::Kde => {
                setting::kde_program(&around, "kreadconfig")?;
                setting::kde_program(&around, "kwriteconfig")?;
            }
            Desktop::Xfce => setting::can_write_xfce(&around)?,
            Desktop::Default => themes::default_is_read(&around)?,
        }
        Ok(Self {
            around,
            desktop,
            tell_kde: false,
            xfce: setting::XfceCache::default(),
        })
    }

    pub fn desktop(&self) -> Desktop {
        self.desktop
    }

    /// Whether what is on the screen changes now, or only programs opened from now on see it.
    pub fn takes_effect_now(&self) -> bool {
        match self.desktop {
            Desktop::Gsettings(_) | Desktop::Xfce => true,
            Desktop::Kde => program::find(&self.around, "dbus-send").is_some(),
            Desktop::Default => false,
        }
    }

    /// What installs the themes of packs and says which state corresponds to each one.
    pub fn wardrobe(&self) -> Wardrobe {
        Wardrobe::new(self.around.clone(), self.desktop)
    }
}

/// The real ones. Whoever writes here moves what the user sees, so it takes an explicit action of theirs.
pub fn of_this_user() -> Result<LinuxPointers> {
    LinuxPointers::new(Surroundings::of_this_process()?)
}

impl PointerSystem for LinuxPointers {
    fn read(&self, names: &[&str]) -> Result<State> {
        names
            .iter()
            .map(|name| {
                Ok((
                    (*name).to_owned(),
                    Setting::of(name)?.read(&self.around, &self.xfce)?,
                ))
            })
            .collect()
    }

    fn cursor_size(&self) -> Option<(String, Option<String>)> {
        let key = match self.desktop {
            Desktop::Gsettings(schema) => setting::gsettings_size_name(schema),
            Desktop::Kde => setting::KDE_SIZE_NAME.to_owned(),
            Desktop::Xfce => setting::XFCE_SIZE_NAME.to_owned(),
            Desktop::Default => return None,
        };
        let setting = Setting::of(&key).ok()?;
        let value = setting.read(&self.around, &self.xfce).ok()?;
        if !setting.accepts(&value) {
            return None;
        }
        Some((
            key,
            match value {
                Value::Text(size) => Some(size),
                _ => None,
            },
        ))
    }

    fn valid_record_state(&self, state: &State) -> bool {
        state
            .iter()
            .all(|(name, value)| Setting::of(name).is_ok_and(|setting| setting.accepts(value)))
    }

    fn matches_pack(
        &self,
        pack: &cursor_core::library::Installed,
        current: &State,
        expected: &State,
    ) -> bool {
        current == expected || themes::wears_legacy(&self.around, pack, current, expected)
    }

    fn check_resources(&self, state: &State) -> Result<()> {
        for (name, value) in state {
            let setting = Setting::of(name)?;
            if !setting.is_size()
                && let Value::Text(value) = value
            {
                themes::check_setting(&self.around, setting, value)?;
            }
        }
        Ok(())
    }

    fn write(&mut self, state: &State) -> Result<()> {
        // All the names are understood before any of them is written.
        let settings = state
            .iter()
            .map(|(name, value)| Ok((Setting::of(name)?, value)))
            .collect::<Result<Vec<(Setting, &Value)>>>()?;
        for (setting, value) in settings {
            self.tell_kde |= matches!(setting, Setting::Kde | Setting::KdeSize);
            setting.write(&self.around, value)?;
            self.xfce.remember_write(setting, value);
        }
        Ok(())
    }

    fn announce_restoration(&mut self, state: &State) -> Result<()> {
        self.tell_kde |=
            state.contains_key(setting::KDE_NAME) || state.contains_key(setting::KDE_SIZE_NAME);
        self.announce()
    }

    fn announce(&mut self) -> Result<()> {
        // gsettings tells by itself and files are read when a program starts. Only KDE needs a word.
        if std::mem::take(&mut self.tell_kde) {
            setting::tell_kde(&self.around);
        }
        Ok(())
    }
}
