//! The settings, each one by a name that says where it lives. A change kept in the history can be taken back
//! even from another desktop, because its name is enough to find it.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};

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
    XfceSize,
    /// `~/.icons/default/index.theme`, whole.
    Default,
}

pub const KDE_NAME: &str = "kde:cursorTheme";
pub const KDE_SIZE_NAME: &str = "kde:cursor-size";
pub const XFCE_NAME: &str = "xfce:CursorThemeName";
pub const XFCE_SIZE_NAME: &str = "xfce:CursorThemeSize";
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
            XFCE_SIZE_NAME => Ok(Self::XfceSize),
            DEFAULT_NAME => Ok(Self::Default),
            _ => schema.ok_or_else(|| refused(format!("{name:?} is not a setting of Linux"))),
        }
    }

    pub fn read(self, around: &Surroundings, xfce: &XfceCache) -> Result<Value> {
        match self {
            Self::Gsettings(schema, folder) => read_gsettings(around, schema, folder),
            Self::GsettingsSize(schema, folder) => read_gsettings_size(around, schema, folder),
            Self::Kde => read_kde(around, "cursorTheme"),
            Self::KdeSize => read_kde(around, "cursorSize"),
            Self::Xfce => read_xfce(around, xfce, XFCE_THEME),
            Self::XfceSize => read_xfce(around, xfce, XFCE_SIZE),
            Self::Default => read_default(&default_file(around)?),
        }
    }

    pub fn is_size(self) -> bool {
        matches!(
            self,
            Self::GsettingsSize(..) | Self::KdeSize | Self::XfceSize
        )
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
            Self::Xfce => write_xfce(around, XFCE_THEME, "string", text),
            Self::XfceSize => write_xfce(around, XFCE_SIZE, "int", text),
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
const XFCE_THEME: &str = "/Gtk/CursorThemeName";
const XFCE_SIZE: &str = "/Gtk/CursorThemeSize";
const XFCE_LIST: [&str; 3] = ["--channel", "xsettings", "--list"];

#[derive(Default)]
pub struct XfceCache {
    theme_system: OnceLock<Option<Value>>,
    size_system: OnceLock<Option<Value>>,
    written: Mutex<XfceWritten>,
}

#[derive(Default)]
struct XfceWritten {
    theme: Option<Value>,
    size: Option<Value>,
}

impl XfceCache {
    pub fn remember_write(&self, setting: Setting, value: &Value) {
        let mut written = self.written.lock().unwrap_or_else(PoisonError::into_inner);
        let kept = matches!(value, Value::Text(_)).then(|| value.clone());
        match setting {
            Setting::Xfce => written.theme = kept,
            Setting::XfceSize => written.size = kept,
            _ => {}
        }
    }

    fn matches_written(&self, property: &str, now: &Value) -> bool {
        let mut written = self.written.lock().unwrap_or_else(PoisonError::into_inner);
        let slot = if property == XFCE_SIZE {
            &mut written.size
        } else {
            &mut written.theme
        };
        if slot.as_ref() == Some(now) {
            true
        } else {
            *slot = None;
            false
        }
    }

    fn clear_written(&self, property: &str) {
        let mut written = self.written.lock().unwrap_or_else(PoisonError::into_inner);
        if property == XFCE_SIZE {
            written.size = None;
        } else {
            written.theme = None;
        }
    }

    fn system_value(&self, around: &Surroundings, property: &str) -> Result<Option<Value>> {
        let slot = if property == XFCE_SIZE {
            &self.size_system
        } else {
            &self.theme_system
        };
        if let Some(cached) = slot.get() {
            return Ok(cached.clone());
        }
        let value = xfce_system_value(around, property)?;
        let _ = slot.set(value.clone());
        Ok(value)
    }
}

pub fn can_write_xfce(around: &Surroundings) -> Result<()> {
    program::run(around, XFCE_QUERY, &XFCE_LIST, &[])?;
    xfce_unlocked(around, XFCE_THEME)
}

fn xfce_value(around: &Surroundings, property: &str) -> Result<Value> {
    let properties = program::run(around, XFCE_QUERY, &XFCE_LIST, &[])?;
    if !properties.lines().any(|name| name == property) {
        return Ok(Value::Missing);
    }
    if property == XFCE_SIZE && program::find(around, "gdbus").is_some() {
        let said = xfce_dbus(around, "org.xfce.Xfconf.GetProperty", property)?;
        let size = said
            .strip_prefix("(<")
            .and_then(|value| value.strip_suffix(">,)"))
            .and_then(|value| value.parse::<i32>().ok())
            .ok_or_else(|| refused("Xfce did not return an integer cursor size"))?;
        Ok(Value::Text(size.to_string()))
    } else {
        let args = ["--channel", "xsettings", "--property", property];
        let value = Value::Text(program::run(around, XFCE_QUERY, &args, &[])?);
        let setting = if property == XFCE_SIZE {
            Setting::XfceSize
        } else {
            Setting::Xfce
        };
        if !setting.accepts(&value) {
            return Err(refused("Xfce did not return a cursor theme or size"));
        }
        Ok(value)
    }
}

fn xfce_dbus(around: &Surroundings, method: &str, property: &str) -> Result<String> {
    program::run(
        around,
        "gdbus",
        &[
            "call",
            "--session",
            "--dest",
            "org.xfce.Xfconf",
            "--object-path",
            "/org/xfce/Xfconf",
            "--method",
            method,
            "xsettings",
            property,
        ],
        &[],
    )
}

fn xfce_unlocked(around: &Surroundings, property: &str) -> Result<()> {
    // Some systems have Xfce without this tool. A locked setting then refuses the write itself.
    if program::find(around, "gdbus").is_none() {
        return Ok(());
    }
    if xfce_dbus(around, "org.xfce.Xfconf.IsPropertyLocked", property)? == "(false,)" {
        Ok(())
    } else {
        Err(refused(format!("the Xfce setting {property} is locked")))
    }
}

/// Read the system layer through xfconf itself, on a fresh bus with an empty user config folder.
fn xfce_layer(around: &Surroundings, args: &[&str]) -> Result<String> {
    let path = program::find(around, XFCE_QUERY)
        .ok_or_else(|| refused(format!("{XFCE_QUERY} is not installed")))?;
    let path = path
        .to_str()
        .ok_or_else(|| refused("the xfconf program path is not text"))?;
    let mut command = vec!["--", path];
    command.extend(args);
    program::run(around, "dbus-run-session", &command, &[])
}

fn xfce_system_value(around: &Surroundings, property: &str) -> Result<Option<Value>> {
    if program::find(around, "dbus-run-session").is_none() {
        return Ok(None);
    }
    let empty = tempfile::tempdir().map_err(|e| refused(format!("cannot isolate xfconf: {e}")))?;
    let system = Surroundings {
        config_home: Some(empty.path().to_owned()),
        ..around.clone()
    };
    let system_properties = xfce_layer(&system, &XFCE_LIST)?;
    if !system_properties.lines().any(|name| name == property) {
        return Ok(None);
    }
    let args = ["--channel", "xsettings", "--property", property];
    Ok(Some(Value::Text(xfce_layer(&system, &args)?)))
}

fn read_xfce(around: &Surroundings, cache: &XfceCache, property: &str) -> Result<Value> {
    xfce_unlocked(around, property)?;
    let now = xfce_value(around, property)?;
    if now == Value::Missing {
        cache.clear_written(property);
        return Ok(now);
    }
    // Keep an explicit value written in this session visible to history verification,
    // so older Xfce records whose `before` equals the system default still undo cleanly.
    if cache.matches_written(property, &now) {
        return Ok(now);
    }
    // A value equal to the system default is treated as unset: undoing runs `--reset`
    // and leaves the user with that same inherited setting.
    if cache.system_value(around, property)?.as_ref() == Some(&now) {
        return Ok(Value::Missing);
    }
    Ok(now)
}

fn write_xfce(around: &Surroundings, property: &str, kind: &str, text: Option<&str>) -> Result<()> {
    let mut args = vec!["--channel", "xsettings", "--property", property];
    let value;
    if let Some(text) = text {
        if xfce_value(around, property)? == Value::Missing {
            args.extend(["--create", "--type", kind]);
        }
        // Keep the existing type, and pass even a name starting in '-' as one argument.
        value = format!("--set={text}");
        args.push(&value);
    } else {
        args.push("--reset");
    }
    // GLib decodes option arguments with the process locale. Rust supplies UTF-8 setting names.
    program::run(around, XFCE_QUERY, &args, &[("LC_ALL", "C.UTF-8")]).map(drop)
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
