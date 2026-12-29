//! The settings, each one by a name that says where it lives. A change kept in the history can be taken back
//! even from another desktop, because its name is enough to find it.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use cursor_core::system::Value;
use cursor_core::{Error, Result};

use crate::{Surroundings, program, refused};

pub const GNOME: &str = "org.gnome.desktop.interface";
pub const CINNAMON: &str = "org.cinnamon.desktop.interface";
pub const MATE: &str = "org.mate.peripherals-mouse";
/// Each schema and the folder where dconf keeps it.
const SCHEMAS: [(&str, &str); 3] = [
    (GNOME, "/org/gnome/desktop/interface/"),
    (CINNAMON, "/org/cinnamon/desktop/interface/"),
    (MATE, "/org/mate/desktop/peripherals/mouse/"),
];
const KEY: &str = "cursor-theme";
const SIZE: &str = "cursor-size";
/// What `kreadconfig` is asked to say when there is nothing.
const NOTHING: &str = "curseta:nothing"; // The first name of the application. Saved records may have it.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    Gsettings(&'static str, &'static str),
    GsettingsSize(&'static str, &'static str),
    Kde,
    KdeSize,
    Xfce,
    /// `~/.icons/default/index.theme`, whole.
    Default,
}

pub const KDE_NAME: &str = "kde:cursorTheme";
pub const KDE_SIZE_NAME: &str = "kde:cursor-size";
pub const XFCE_NAME: &str = "xfce:CursorThemeName";
pub const DEFAULT_NAME: &str = "xcursor:default";

pub fn gsettings_name(schema: &str) -> String {
    format!("gsettings:{schema}")
}

pub fn gsettings_size_name(schema: &str) -> String {
    format!("gsettings:{schema}:{SIZE}")
}

impl Setting {
    pub fn of(name: &str) -> Result<Self> {
        let schema = name.strip_prefix("gsettings:").and_then(|s| {
            let size = s.strip_suffix(":cursor-size");
            SCHEMAS
                .iter()
                .find(|(known, _)| *known == size.unwrap_or(s))
                .map(|(schema, folder)| {
                    if size.is_some() {
                        Self::GsettingsSize(schema, folder)
                    } else {
                        Self::Gsettings(schema, folder)
                    }
                })
        });
        match name {
            KDE_NAME => Ok(Self::Kde),
            KDE_SIZE_NAME => Ok(Self::KdeSize),
            XFCE_NAME => Ok(Self::Xfce),
            DEFAULT_NAME => Ok(Self::Default),
            _ => schema.ok_or_else(|| refused(format!("{name:?} is not a setting of Linux"))),
        }
    }

    pub fn read(self, around: &Surroundings) -> Result<Value> {
        match self {
            Self::Gsettings(schema, folder) => read_gsettings(around, schema, folder),
            Self::GsettingsSize(schema, folder) => read_gsettings_size(around, schema, folder),
            Self::Kde => read_kde(around, "cursorTheme"),
            Self::KdeSize => read_kde(around, "cursorSize"),
            Self::Xfce => read_xfce(around),
            Self::Default => read_default(&default_file(around)?),
        }
    }

    pub fn is_size(self) -> bool {
        matches!(self, Self::GsettingsSize(..) | Self::KdeSize)
    }

    pub fn accepts(self, value: &Value) -> bool {
        match value {
            Value::Missing => true,
            Value::Text(value) if self == Self::Xfce => !value.contains(['\n', '\r', '\0']),
            Value::Text(value) => !self.is_size() || value.parse::<i32>().is_ok(),
            _ => false,
        }
    }

    pub fn write(self, around: &Surroundings, value: &Value) -> Result<()> {
        if !self.accepts(value) {
            return Err(refused("invalid Linux setting value"));
        }
        let text = match value {
            Value::Text(text) => Some(text.as_str()),
            Value::Missing => None,
            _ => return Err(refused("a setting of Linux is text")),
        };
        match self {
            Self::Gsettings(schema, _) => {
                let quoted = text.map(quote);
                let args = match &quoted {
                    Some(value) => vec!["set", schema, KEY, value],
                    None => vec!["reset", schema, KEY],
                };
                program::run(around, "gsettings", &args, &[]).map(drop)
            }
            Self::GsettingsSize(schema, _) => {
                if let Some(size) = text {
                    program::run(around, "gsettings", &["set", schema, SIZE, size], &[])?;
                } else {
                    program::run(around, "gsettings", &["reset", schema, SIZE], &[])?;
                }
                Ok(())
            }
            Self::Kde => write_kde(around, "cursorTheme", text),
            Self::KdeSize => write_kde(around, "cursorSize", text),
            Self::Xfce => write_xfce(around, text),
            Self::Default => write_default(&default_file(around)?, text),
        }
    }
}

/// Fails when the schema is not there or the administrator locked it.
pub fn can_write_gsettings(around: &Surroundings, schema: &str) -> Result<()> {
    if program::run(around, "gsettings", &["writable", schema, KEY], &[])? == "true" {
        Ok(())
    } else {
        Err(refused(format!("{schema} {KEY} cannot be written")))
    }
}

/// Nothing when the user has not chosen, so that taking a change back leaves it following the default.
fn read_gsettings(around: &Surroundings, schema: &str, folder: &str) -> Result<Value> {
    let get = |variables: &[(&str, &str)]| {
        let said = program::run(around, "gsettings", &["get", schema, KEY], variables)?;
        unquote(&said).ok_or_else(|| refused(format!("gsettings said {said:?}, which is not text")))
    };
    let now = get(&[])?;
    // `gsettings` cannot say who chose. `dconf`, which keeps what the user chose, can.
    let chosen = program::find(around, "dconf").is_some()
        && !program::run(around, "dconf", &["read", &format!("{folder}{KEY}")], &[])?.is_empty();
    // Without it, a value that is the default one is taken as not chosen: it looks the same.
    Ok(
        if !chosen && now == get(&[("GSETTINGS_BACKEND", "memory")])? {
            Value::Missing
        } else {
            Value::Text(now)
        },
    )
}

/// A system dconf value can hide whether the user also pinned that size. Refuse that case.
fn read_gsettings_size(around: &Surroundings, schema: &str, folder: &str) -> Result<Value> {
    if std::env::var_os("GSETTINGS_BACKEND").is_some_and(|backend| backend != "dconf")
        || program::run(around, "gsettings", &["writable", schema, SIZE], &[])? != "true"
    {
        return Err(refused(
            "the desktop cursor size cannot be saved and restored",
        ));
    }
    let path = format!("{folder}{SIZE}");
    if !program::run(around, "dconf", &["read", "-d", &path], &[])?.is_empty() {
        return Err(refused(
            "a system dconf database provides a default cursor size",
        ));
    }
    let size = program::run(around, "dconf", &["read", &path], &[])?;
    if size.is_empty() {
        Ok(Value::Missing)
    } else if let Ok(number) = size.parse::<i32>() {
        Ok(Value::Text(number.to_string()))
    } else {
        Err(refused("dconf did not return an integer cursor size"))
    }
}

/// A string as `GVariant` writes it.
fn quote(text: &str) -> String {
    let mut out = String::from("'");
    for c in text.chars() {
        match c {
            '\\' | '\'' => out.extend(['\\', c]),
            c if c.is_control() => out += &format!("\\u{:04x}", u32::from(c)),
            c => out.push(c),
        }
    }
    out.push('\'');
    out
}

fn unquote(text: &str) -> Option<String> {
    let mark = text.chars().next().filter(|c| matches!(c, '\'' | '"'))?;
    let mut inside = text.strip_prefix(mark)?.strip_suffix(mark)?.chars();
    let mut out = String::new();
    while let Some(c) = inside.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        out.push(match inside.next()? {
            c @ ('\\' | '\'' | '"') => c,
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            long @ ('u' | 'U') => {
                let digits: String = inside
                    .by_ref()
                    .take(if long == 'u' { 4 } else { 8 })
                    .collect();
                char::from_u32(u32::from_str_radix(&digits, 16).ok()?)?
            }
            _ => return None,
        });
    }
    Some(out)
}

/// The one of the running Plasma, or the one that there is.
pub fn kde_program(around: &Surroundings, name: &str) -> Result<String> {
    let order = if around.kde_version.as_deref() == Some("5") {
        ["5", "6"]
    } else {
        ["6", "5"]
    };
    order
        .iter()
        .map(|version| format!("{name}{version}"))
        .find(|p| program::find(around, p).is_some())
        .ok_or_else(|| refused(format!("{name}{} is not installed", order[0])))
}

fn kde_key(key: &str) -> [&str; 6] {
    ["--file", "kcminputrc", "--group", "Mouse", "--key", key]
}

/// Only the file of the user: what the computer or the global theme say has to keep coming through.
fn read_kde(around: &Surroundings, key: &str) -> Result<Value> {
    let program_name = kde_program(around, "kreadconfig")?;
    let args = [&kde_key(key)[..], &["--default", NOTHING]].concat();
    let none = [("XDG_CONFIG_DIRS", "/nonexistent")];
    let said = program::run(around, &program_name, &args, &none)?;
    Ok(if said == NOTHING {
        Value::Missing
    } else {
        Value::Text(said)
    })
}

fn write_kde(around: &Surroundings, key: &str, value: Option<&str>) -> Result<()> {
    let program_name = kde_program(around, "kwriteconfig")?;
    let mut args = kde_key(key).to_vec();
    match value {
        // So that a value with a dash in front is not taken as an option.
        Some(value) => args.extend(["--", value]),
        None => args.push("--delete"),
    }
    program::run(around, &program_name, &args, &[]).map(drop)
}

/// Tells Plasma that the pointers changed, as its own settings do (`KGlobalSettings::CursorChanged` is 5).
/// The setting is already written, so a failure here only means that it shows later.
pub fn tell_kde(around: &Surroundings) {
    let args = [
        "--session",
        "--type=signal",
        "/KGlobalSettings",
        "org.kde.KGlobalSettings.notifyChange",
        "int32:5",
        "int32:0",
    ];
    let _ = program::run(around, "dbus-send", &args, &[]);
}

const XFCE_QUERY: &str = "xfconf-query";
const XFCE_PROPERTY: &str = "/Gtk/CursorThemeName";
const XFCE_ARGS: [&str; 4] = ["--channel", "xsettings", "--property", XFCE_PROPERTY];

fn read_xfce(around: &Surroundings) -> Result<Value> {
    // Listing distinguishes a missing property from a failed read.
    let properties = program::run(
        around,
        XFCE_QUERY,
        &["--channel", "xsettings", "--list"],
        &[],
    )?;
    if !properties.lines().any(|property| property == XFCE_PROPERTY) {
        return Ok(Value::Missing);
    }
    let theme = Value::Text(program::run(around, XFCE_QUERY, &XFCE_ARGS, &[])?);
    if Setting::Xfce.accepts(&theme) {
        Ok(theme)
    } else {
        Err(refused("Xfce did not return a cursor theme name"))
    }
}

fn write_xfce(around: &Surroundings, theme: Option<&str>) -> Result<()> {
    let mut args = XFCE_ARGS.to_vec();
    let value;
    if let Some(theme) = theme {
        if read_xfce(around)? == Value::Missing {
            args.extend(["--create", "--type", "string"]);
        }
        // Keep the existing type, and pass even a name starting in '-' as one argument.
        value = format!("--set={theme}");
        args.push(&value);
    } else {
        args.push("--reset");
    }
    program::run(around, XFCE_QUERY, &args, &[]).map(drop)
}

/// A link there leads to somebody else's file, and replacing it would not give it back.
pub fn default_file(around: &Surroundings) -> Result<PathBuf> {
    let mut path = around.home.join(".icons");
    for part in ["default", "index.theme"] {
        path.push(part);
        if path.symlink_metadata().is_ok_and(|m| m.is_symlink()) {
            return Err(refused(format!("{} is a link", path.display())));
        }
    }
    Ok(path)
}

/// The whole file, one character for each byte, so that any old contents go back as they were.
fn read_default(path: &Path) -> Result<Value> {
    match fs::read(path) {
        Ok(bytes) => Ok(Value::Text(bytes.into_iter().map(char::from).collect())),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Value::Missing),
        Err(source) => Err(Error::Io {
            path: path.to_owned(),
            source,
        }),
    }
}

fn write_default(path: &Path, value: Option<&str>) -> Result<()> {
    let io = |source| Error::Io {
        path: path.to_owned(),
        source,
    };
    let Some(text) = value else {
        return match fs::remove_file(path) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(io(e)),
            _ => Ok(()),
        };
    };
    let bytes = text
        .chars()
        .map(u8::try_from)
        .collect::<std::result::Result<Vec<u8>, _>>()
        .map_err(|_| refused("the contents are not those of a file"))?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(io)?;
    }
    // Written beside, in a file that did not exist, and moved into its place.
    let beside = path.with_file_name(format!(".punterola-{}", std::process::id()));
    let mut file = fs::File::options()
        .write(true)
        .create_new(true)
        .open(&beside)
        .map_err(io)?;
    let done = file
        .write_all(&bytes)
        .and_then(|()| match fs::metadata(path) {
            Ok(old) => file.set_permissions(old.permissions()),
            Err(_) => Ok(()),
        })
        .and_then(|()| file.sync_all())
        .and_then(|()| fs::rename(&beside, path));
    done.map_err(|e| {
        let _ = fs::remove_file(&beside);
        io(e)
    })
}
