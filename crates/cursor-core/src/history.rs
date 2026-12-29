//! The time machine: every change is written down before it is made, and it can be taken back exactly.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::system::{PointerSystem, State};
use crate::{Error, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    /// Written down, and maybe half made if the program died there.
    Pending,
    Applied,
    Undone,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    pub id: u64,
    /// Seconds since 1970, given by whoever asks for the change.
    pub time: u64,
    pub title: String,
    pub phase: Phase,
    pub before: State,
    pub after: State,
}

pub struct History {
    root: PathBuf,
}

impl History {
    pub fn open(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        std::fs::create_dir_all(&root).map_err(Error::io(&root))?;
        Ok(Self { root })
    }

    /// The changes from the newest to the oldest.
    pub fn list(&self) -> Result<Vec<Change>> {
        let mut changes = Vec::new();
        for entry in std::fs::read_dir(&self.root).map_err(Error::io(&self.root))? {
            let path = entry.map_err(Error::io(&self.root))?.path();
            if path.extension().is_some_and(|e| e == "json") {
                changes.push(serde_json::from_slice::<Change>(
                    &std::fs::read(&path).map_err(Error::io(&path))?,
                )?);
            }
        }
        changes.sort_by_key(|c| std::cmp::Reverse(c.id));
        Ok(changes)
    }

    fn save(&self, change: &Change) -> Result<()> {
        write_whole(
            &self.root.join(format!("{:08}.json", change.id)),
            &serde_json::to_vec_pretty(change)?,
        )
    }

    /// One process at a time. The file is let go when the guard goes, even if the program dies.
    fn lock(&self) -> Result<std::fs::File> {
        let path = self.root.join(".lock");
        let file = std::fs::File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(Error::io(&path))?;
        file.lock().map_err(Error::io(&path))?;
        Ok(file)
    }

    /// Makes a change. If the desktop refuses, everything goes back to how it was before returning.
    pub fn apply(
        &self,
        system: &mut dyn PointerSystem,
        title: &str,
        after: State,
        time: u64,
    ) -> Result<Change> {
        let _lock = self.lock()?;
        self.recover(system)?;
        let before = system.read(&names(&after))?;
        let id = self.list()?.first().map_or(1, |c| c.id + 1);
        let mut change = Change {
            id,
            time,
            title: title.to_owned(),
            phase: Phase::Pending,
            before,
            after,
        };
        self.save(&change)?;
        if let Err(cause) = put(system, &change.after) {
            if let Err(repair) = put(system, &change.before) {
                return Err(Error::Broken {
                    cause: cause.to_string(),
                    repair: repair.to_string(),
                });
            }
            change.phase = Phase::Undone;
            self.save(&change)?;
            return Err(cause);
        }
        change.phase = Phase::Applied;
        self.save(&change)?;
        Ok(change)
    }

    /// Takes back one change, only if nobody has touched its settings since.
    pub fn undo(&self, system: &mut dyn PointerSystem, id: u64) -> Result<()> {
        let _lock = self.lock()?;
        self.recover(system)?;
        let change = self
            .list()?
            .into_iter()
            .find(|c| c.id == id && c.phase == Phase::Applied)
            .ok_or(Error::NoChange(id))?;
        self.take_back(system, change)
    }

    /// Goes back to how things were before a change, taking back the later ones too. It stops at the first conflict.
    pub fn go_before(&self, system: &mut dyn PointerSystem, id: u64) -> Result<usize> {
        let _lock = self.lock()?;
        self.recover(system)?;
        let later: Vec<_> = self
            .list()?
            .into_iter()
            .filter(|c| c.id >= id && c.phase == Phase::Applied)
            .collect();
        if later.last().is_none_or(|c| c.id != id) {
            return Err(Error::NoChange(id));
        }
        let count = later.len();
        later
            .into_iter()
            .try_for_each(|c| self.take_back(system, c))?;
        Ok(count)
    }

    fn take_back(&self, system: &mut dyn PointerSystem, mut change: Change) -> Result<()> {
        if system.read(&names(&change.after))? != change.after {
            return Err(Error::Conflict);
        }
        if let Err(cause) = put(system, &change.before) {
            return match put(system, &change.after) {
                Ok(()) => Err(cause),
                Err(repair) => Err(Error::Broken {
                    cause: cause.to_string(),
                    repair: repair.to_string(),
                }),
            };
        }
        change.phase = Phase::Undone;
        self.save(&change)
    }

    /// Finishes what a dead program left in the middle. Each setting has to be the old one or the new one: otherwise it is of somebody else.
    fn recover(&self, system: &mut dyn PointerSystem) -> Result<()> {
        for mut change in self
            .list()?
            .into_iter()
            .filter(|c| c.phase == Phase::Pending)
        {
            let now = system.read(&names(&change.after))?;
            if now
                .iter()
                .all(|(n, v)| change.before.get(n) == Some(v) || change.after.get(n) == Some(v))
            {
                put(system, &change.before)?;
            }
            change.phase = Phase::Undone;
            self.save(&change)?;
        }
        Ok(())
    }
}

fn names(state: &State) -> Vec<&str> {
    state.keys().map(String::as_str).collect()
}

/// Writes, tells, and looks at whether it is really there.
fn put(system: &mut dyn PointerSystem, state: &State) -> Result<()> {
    system.write(state)?;
    system.announce()?;
    if system.read(&names(state))? == *state {
        Ok(())
    } else {
        Err(Error::System("the settings did not stay".into()))
    }
}

/// A file that is whole or is not there: written beside and moved into its place.
pub fn write_whole(path: &Path, data: &[u8]) -> Result<()> {
    let beside = path.with_extension("tmp");
    let write = || {
        let mut file = std::fs::File::create(&beside)?;
        file.write_all(data)?;
        file.sync_all()?;
        std::fs::rename(&beside, path)
    };
    write().map_err(|e| {
        let _ = std::fs::remove_file(&beside);
        Error::io(path)(e)
    })
}
