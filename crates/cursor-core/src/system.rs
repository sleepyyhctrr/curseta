//! What a desktop has to know how to do. The guarantees are in [`crate::history`] and are the same for all.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// A setting exactly as it was, because it has to be possible to give it back. A missing one is not the same as an empty one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Value {
    Missing,
    Text(String),
    /// Text with variables inside, such as `%SystemRoot%`.
    Expand(String),
    Number(u32),
}

/// Some settings by their name. In Windows, the values of `Control Panel\Cursors`; in Linux, the theme and its size.
pub type State = BTreeMap<String, Value>;

pub trait PointerSystem {
    /// The settings with these names as they are now, with [`Value::Missing`] for the ones that do not exist.
    fn read(&self, names: &[&str]) -> Result<State>;
    /// The setting name and stored size, if it can be changed and restored on this desktop.
    fn cursor_size(&self) -> Option<(String, Option<String>)> {
        None
    }

    /// Checks the names and value types in a journal record without touching the desktop.
    fn valid_record_state(&self, _state: &State) -> bool {
        true
    }

    /// Recognises the pack behind the current settings, including settings written by earlier versions.
    fn matches_pack(
        &self,
        _pack: &crate::library::Installed,
        current: &State,
        expected: &State,
    ) -> bool {
        current == expected
    }

    /// Checks that every resource named by these settings is available.
    fn check_resources(&self, _state: &State) -> Result<()> {
        Ok(())
    }

    /// Writes these settings and no other.
    fn write(&mut self, state: &State) -> Result<()>;
    /// Tells the desktop to look at them again.
    fn announce(&mut self) -> Result<()>;

    /// Refresh the settings after restoration, including after a restart with no writes left.
    fn announce_restoration(&mut self, _state: &State) -> Result<()> {
        self.announce()
    }
}

/// A desktop that only exists in memory. The tests and the demonstration use it, so they never move a real pointer.
#[derive(Clone, Debug, Default)]
pub struct MemorySystem {
    pub state: State,
    pub announced: usize,
    /// Fails after writing this many settings, as a real one could.
    pub fail_after: Option<usize>,
}

impl PointerSystem for MemorySystem {
    fn read(&self, names: &[&str]) -> Result<State> {
        Ok(names
            .iter()
            .map(|n| {
                (
                    (*n).to_owned(),
                    self.state.get(*n).cloned().unwrap_or(Value::Missing),
                )
            })
            .collect())
    }
    fn write(&mut self, state: &State) -> Result<()> {
        for (i, (name, value)) in state.iter().enumerate() {
            if self.fail_after == Some(i) {
                self.fail_after = None;
                return Err(Error::System("simulated failure".into()));
            }
            if *value == Value::Missing {
                self.state.remove(name);
            } else {
                self.state.insert(name.clone(), value.clone());
            }
        }
        Ok(())
    }
    fn announce(&mut self) -> Result<()> {
        self.announced += 1;
        Ok(())
    }
}
