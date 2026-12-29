//! The pointers of Windows: the values of a key of the current user, and the call that makes it look at them again.
//! It needs no administrator and leaves nothing running.
#![cfg(windows)]

use cursor_core::system::{PointerSystem, State, Value};
use cursor_core::{Error, Result};
use windows_registry::{CURRENT_USER, Key, Type};

/// `ERROR_FILE_NOT_FOUND` as a result: the value does not exist.
const NOT_FOUND: i32 = 0x8007_0002_u32 as i32;

pub struct WindowsPointers {
    key: Key,
    tell: fn() -> Result<()>,
}

fn refused(error: windows_result::Error) -> Error {
    Error::System(error.to_string())
}

impl WindowsPointers {
    /// The real ones. Whoever writes here moves what the user sees, so it takes an explicit action of theirs.
    pub fn of_this_user() -> Result<Self> {
        Self::at(r"Control Panel\Cursors", tell_windows)
    }

    /// Other key and other way of telling, so that the tests never change a pointer.
    pub fn at(path: &str, tell: fn() -> Result<()>) -> Result<Self> {
        let key = CURRENT_USER
            .options()
            .read()
            .write()
            .create()
            .open(path)
            .map_err(refused)?;
        Ok(Self { key, tell })
    }
}

impl PointerSystem for WindowsPointers {
    fn read(&self, names: &[&str]) -> Result<State> {
        let mut state = State::new();
        for name in names {
            let value = match self.key.get_value(name) {
                Ok(value) => match value.ty() {
                    // Taken as it is written: with its variables, which are for Windows to solve.
                    Type::String => Value::Text(value.try_into().map_err(refused)?),
                    Type::ExpandString => Value::Expand(value.try_into().map_err(refused)?),
                    Type::U32 => Value::Number(value.try_into().map_err(refused)?),
                    // It could not be given back exactly, so it is better not to begin.
                    other => {
                        return Err(Error::System(format!(
                            "{name:?} has a type that is not known: {other:?}"
                        )));
                    }
                },
                Err(error) if error.code().0 == NOT_FOUND => Value::Missing,
                Err(error) => return Err(refused(error)),
            };
            state.insert((*name).to_owned(), value);
        }
        Ok(state)
    }

    fn valid_record_state(&self, state: &State) -> bool {
        state.iter().all(|(name, value)| match name.as_str() {
            "Scheme Source" => matches!(value, Value::Missing | Value::Number(_)),
            "" => matches!(value, Value::Missing | Value::Text(_) | Value::Expand(_)),
            _ => {
                cursor_core::Role::ALL
                    .iter()
                    .any(|role| role.name() == name)
                    && matches!(value, Value::Missing | Value::Text(_) | Value::Expand(_))
            }
        })
    }

    fn check_resources(&self, state: &State) -> Result<()> {
        for (role, value) in state {
            if cursor_core::Role::from_name(role).is_none() {
                continue;
            }
            let path = match value {
                Value::Text(path) => path.clone(),
                Value::Expand(path) => expand_path(path),
                _ => continue,
            };
            let path = std::path::Path::new(&path);
            if !path.as_os_str().is_empty() && !path.is_file() {
                return Err(Error::MissingResource(path.into()));
            }
        }
        Ok(())
    }

    fn write(&mut self, state: &State) -> Result<()> {
        for (name, value) in state {
            match value {
                Value::Text(text) => self.key.set_string(name, text),
                Value::Expand(text) => self.key.set_expand_string(name, text),
                Value::Number(number) => self.key.set_u32(name, *number),
                Value::Missing => match self.key.remove_value(name) {
                    Err(error) if error.code().0 == NOT_FOUND => Ok(()),
                    other => other,
                },
            }
            .map_err(refused)?;
        }
        Ok(())
    }

    fn announce(&mut self) -> Result<()> {
        (self.tell)()
    }
}

fn expand_path(path: &str) -> String {
    let mut out = String::new();
    let mut tail = path;
    while let Some((head, name, rest)) = tail.split_once('%').and_then(|(head, suffix)| {
        let (name, rest) = suffix.split_once('%')?;
        Some((head, name, rest))
    }) {
        out.push_str(head);
        if let Ok(value) = std::env::var(name) {
            out.push_str(&value);
        } else {
            out.push('%');
            out.push_str(name);
            out.push('%');
        }
        tail = rest;
    }
    out.push_str(tail);
    out
}

/// The only documented way. It does not restart anything.
#[allow(unsafe_code)]
fn tell_windows() -> Result<()> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_SETCURSORS, SPIF_SENDCHANGE, SystemParametersInfoW,
    };
    // SAFETY: this action reads the registry and takes neither a number nor a pointer.
    let done =
        unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, std::ptr::null_mut(), SPIF_SENDCHANGE) };
    if done == 0 {
        Err(Error::System(std::io::Error::last_os_error().to_string()))
    } else {
        Ok(())
    }
}

/// Whether the user reads Windows in Spanish. Nothing when it cannot be known.
pub fn speaks_spanish() -> Option<bool> {
    let names = CURRENT_USER
        .open(r"Control Panel\International")
        .ok()?
        .get_string("LocaleName")
        .ok()?;
    Some(names.to_lowercase().starts_with("es"))
}
