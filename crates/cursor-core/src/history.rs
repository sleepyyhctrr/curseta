//! The time machine: every change is written down before it is made, and it can be taken back exactly.

use std::collections::BTreeSet;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::files;
use crate::system::{PointerSystem, State};
use crate::{Error, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    /// Written down, and maybe half made if the program died there.
    Pending,
    Applied,
    Restoring,
    Conflict,
    PartlyRestored,
    Undone,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    pub id: u64,
    /// Seconds since 1970, given by whoever asks for the change.
    pub time: u64,
    pub title: String,
    pub phase: Phase,
    /// Whether this change deliberately returned to the original settings of a chain.
    #[serde(default, skip_serializing_if = "is_false")]
    pub baseline: bool,
    pub before: State,
    pub after: State,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub conflicts: BTreeSet<String>,
    /// Settings that already led to a missing file before the change. They go back as they were, missing file included.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub lost: BTreeSet<String>,
}

fn is_false(value: &bool) -> bool {
    !*value
}

const MAX_RECORD: u64 = 1024 * 1024;
const ASIDE: &str = ".aside";
const UNFINISHED: &str = ".unfinished";
/// A record that was set aside and that the user has decided to do without.
const LEFT: &str = ".left";

#[derive(Default)]
pub struct HistoryReport {
    pub changes: Vec<Change>,
    pub quarantined: Vec<PathBuf>,
    pub blocked: Option<PathBuf>,
    last_id: u64,
}

impl HistoryReport {
    /// Includes records that have been set aside or explicitly left behind.
    pub fn last_id(&self) -> u64 {
        self.last_id
    }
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
        let _lock = self.lock()?;
        Ok(self.scan(|_| true)?.changes)
    }

    /// Show healthy changes and preserve unreadable records for inspection.
    pub fn inspect(&self, system: &dyn PointerSystem) -> Result<HistoryReport> {
        let _lock = self.lock()?;
        self.scan(|state| system.valid_record_state(state))
    }

    fn scan(&self, valid: impl Fn(&State) -> bool) -> Result<HistoryReport> {
        let mut report = HistoryReport::default();
        for entry in fs::read_dir(&self.root).map_err(Error::io(&self.root))? {
            let path = entry.map_err(Error::io(&self.root))?.path();
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if name.ends_with(LEFT) {
                let original = name.trim_end_matches(LEFT).trim_end_matches(ASIDE);
                if let Some(id) = record_id(original.trim_end_matches(UNFINISHED)) {
                    report.last_id = report.last_id.max(id);
                }
                continue;
            }
            if name.ends_with(ASIDE) {
                report.quarantined.push(path);
                continue;
            }
            if !name.ends_with(".json") {
                continue;
            }
            let change = read_record(&path, MAX_RECORD)
                .and_then(|bytes| serde_json::from_slice::<Change>(&bytes).ok());
            if let Some(change) = change.as_ref().filter(|c| {
                record_id(name) == Some(c.id)
                    && !c.before.is_empty()
                    && c.before.keys().eq(c.after.keys())
                    && c.conflicts.iter().all(|role| c.before.contains_key(role))
                    && (matches!(
                        c.phase,
                        Phase::Restoring | Phase::Conflict | Phase::PartlyRestored
                    ) || c.conflicts.is_empty())
                    && valid(&c.before)
                    && valid(&c.after)
            }) {
                report.changes.push(change.clone());
            } else {
                let unfinished =
                    record_id(name).is_some() && change.is_some_and(|c| c.phase.unfinished());
                let mut aside = self.root.join(format!(
                    "{name}{}{ASIDE}",
                    if unfinished { UNFINISHED } else { "" },
                ));
                while aside.symlink_metadata().is_ok() {
                    aside.as_mut_os_string().push(ASIDE);
                }
                files::rename_new(&path, &aside).map_err(Error::io(&path))?;
                report.quarantined.push(aside);
            }
        }
        report.changes.sort_by_key(|c| std::cmp::Reverse(c.id));
        report.quarantined.sort();
        let latest = report.changes.first().map_or(0, |c| c.id);
        report.last_id = report.last_id.max(latest);
        let marker = self.root.join(".active");
        if marker.symlink_metadata().is_ok() {
            let active = read_record(&marker, 32)
                .and_then(|bytes| String::from_utf8(bytes).ok())
                .and_then(|value| value.parse::<u64>().ok());
            if !report
                .changes
                .iter()
                .any(|change| Some(change.id) == active)
            {
                report.blocked = Some(marker);
            }
        }
        for path in &report.quarantined {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default();
            let original = name.trim_end_matches(ASIDE);
            let id = record_id(original.trim_end_matches(UNFINISHED));
            if let Some(id) = id {
                report.last_id = report.last_id.max(id);
                // Old versions could only leave the newest record pending.
                if (id >= latest || original.ends_with(UNFINISHED))
                    && !report.changes.iter().any(|change| change.id == id)
                {
                    report.blocked = Some(path.clone());
                }
            }
        }
        let mut unfinished = report.changes.iter().filter(|c| c.phase.unfinished());
        if let Some(extra) = unfinished.nth(1) {
            report.blocked = Some(self.root.join(format!("{:08}.json", extra.id)));
        }
        Ok(report)
    }

    /// Goes on without the records that block the history. They stay in the folder, but nothing is restored from them.
    pub fn leave_blocked(&self, system: &dyn PointerSystem) -> Result<()> {
        let _lock = self.lock()?;
        while let Some(path) = self.scan(|state| system.valid_record_state(state))?.blocked {
            let mut left = path.clone();
            left.as_mut_os_string().push(LEFT);
            while left.symlink_metadata().is_ok() {
                left.as_mut_os_string().push(LEFT);
            }
            files::rename_new(&path, &left).map_err(Error::io(&path))?;
        }
        Ok(())
    }

    fn usable(&self, system: &dyn PointerSystem) -> Result<HistoryReport> {
        let report = self.scan(|state| system.valid_record_state(state))?;
        match report.blocked {
            Some(path) => Err(Error::HistoryBlocked(path)),
            None => Ok(report),
        }
    }

    fn mark_active(&self, id: u64) -> Result<()> {
        write_whole(&self.root.join(".active"), id.to_string().as_bytes())
    }

    fn finish(&self, change: &Change) -> Result<()> {
        self.save(change)?;
        let marker = self.root.join(".active");
        match fs::remove_file(&marker) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(Error::io(&marker)(error)),
        }
    }

    fn save(&self, change: &Change) -> Result<()> {
        let bytes = serde_json::to_vec_pretty(change)?;
        if bytes.len() as u64 > MAX_RECORD {
            return Err(Error::TooLarge("the history record"));
        }
        write_whole(&self.root.join(format!("{:08}.json", change.id)), &bytes)
    }

    /// One process at a time. The file is let go when the guard goes, even if the program dies.
    fn lock(&self) -> Result<std::fs::File> {
        files::lock(&self.root.join(".lock"))
    }

    /// Serialize a library edit with desktop changes, without changing any desktop settings.
    pub fn edit_library<T>(&self, edit: impl FnOnce() -> Result<T>) -> Result<T> {
        let _lock = self.lock()?;
        edit()
    }

    /// Makes a change. If the desktop refuses, try to restore the previous settings.
    pub fn apply(
        &self,
        system: &mut dyn PointerSystem,
        title: &str,
        after: State,
        time: u64,
    ) -> Result<Change> {
        self.apply_with(system, title, time, || Ok(after))
    }

    /// Prepares the resources under the same lock as the desktop change.
    pub fn apply_with(
        &self,
        system: &mut dyn PointerSystem,
        title: &str,
        time: u64,
        prepare: impl FnOnce() -> Result<State>,
    ) -> Result<Change> {
        let _lock = self.lock()?;
        self.recover(system)?;
        let after = prepare()?;
        let before = system.read(&names(&after))?;
        let id = self.usable(system)?.last_id;
        self.apply_prepared(system, pending(title, time, before, after, id, false)?)
            .map(|(change, _)| change)
    }

    /// Derive a restoration from the journal while holding the same lock as the write.
    /// An interrupted operation must be resolved separately so it cannot change the chosen baseline.
    /// `expected` is what the user was looking at: a later change from outside is never written over.
    /// The files of the restored settings may be gone, and those settings are returned with the change.
    pub fn apply_from_history(
        &self,
        system: &mut dyn PointerSystem,
        title: &str,
        time: u64,
        expected: &State,
        choose: impl FnOnce(&HistoryReport) -> Result<State>,
    ) -> Result<Option<(Change, BTreeSet<String>)>> {
        let _lock = self.lock()?;
        let report = self.usable(system)?;
        if report
            .changes
            .iter()
            .any(|change| change.phase.unfinished())
        {
            return Err(Error::Conflict);
        }
        let after = choose(&report)?;
        let before = system.read(&names(&after))?;
        if &before != expected {
            return Err(Error::Conflict);
        }
        if before == after {
            return Ok(None);
        }
        let change = pending(title, time, before, after, report.last_id, true)?;
        self.apply_prepared(system, change).map(Some)
    }

    fn apply_prepared(
        &self,
        system: &mut dyn PointerSystem,
        mut change: Change,
    ) -> Result<(Change, BTreeSet<String>)> {
        let (before, after) = (&change.before, &change.after);
        if after.is_empty()
            || !before.keys().eq(after.keys())
            || !system.valid_record_state(before)
            || !system.valid_record_state(after)
        {
            return Err(Error::System("invalid settings for the history".into()));
        }
        let mut missing = BTreeSet::new();
        if change.baseline {
            missing_resources(system, after, &mut missing)?;
        } else {
            system.check_resources(after)?;
        }
        // A pointer whose file is gone is common, and no reason to refuse a new one.
        missing_resources(system, before, &mut change.lost)?;

        if change.baseline && system.read(&names(before))? != *before {
            return Err(Error::Conflict);
        }

        self.save(&change)?;
        self.mark_active(change.id)?;
        let written = if change.baseline {
            self.put_restoration(system, &mut change)
                .and_then(|()| missing_resources(system, &change.after, &mut missing))
        } else {
            put(system, &change.after).and_then(|()| system.check_resources(&change.after))
        };
        if let Err(cause) = written {
            if let Err(repair) = self.resume(system, change, None) {
                return Err(Error::Broken {
                    cause: cause.to_string(),
                    repair: repair.to_string(),
                });
            }
            return Err(cause);
        }
        change.phase = Phase::Applied;
        self.finish(&change)?;
        Ok((change, missing))
    }

    fn put_restoration(&self, system: &mut dyn PointerSystem, change: &mut Change) -> Result<()> {
        for (role, value) in &change.after {
            if system.read(&[role])?.get(role) != change.before.get(role) {
                change.phase = Phase::Conflict;
                change.conflicts.insert(role.clone());
                self.save(change)?;
                return Err(Error::Conflict);
            }
            if Some(value) != change.before.get(role) {
                system.write(&State::from([(role.clone(), value.clone())]))?;
            }
        }
        system.announce_restoration(&change.after)?;
        if system.read(&names(&change.after))? != change.after {
            return Err(Error::Conflict);
        }
        Ok(())
    }

    /// Takes back one change, only if nobody has touched its settings since.
    pub fn undo(&self, system: &mut dyn PointerSystem, id: u64) -> Result<()> {
        let _lock = self.lock()?;
        if self.recover(system)? == Some(id) {
            return Ok(());
        }
        let change = self
            .usable(system)?
            .changes
            .into_iter()
            .find(|c| c.id == id && c.phase == Phase::Applied)
            .ok_or(Error::NoChange(id))?;
        self.take_back(system, change)
    }

    /// Finish an interrupted restoration, leaving the reviewed settings as they are.
    pub fn keep_conflicts(
        &self,
        system: &mut dyn PointerSystem,
        id: u64,
        roles: &BTreeSet<String>,
    ) -> Result<()> {
        let _lock = self.lock()?;
        let change = self
            .usable(system)?
            .changes
            .into_iter()
            .find(|c| c.id == id && c.phase.unfinished())
            .ok_or(Error::NoChange(id))?;
        self.resume(system, change, Some(roles))
    }

    /// Goes back to how things were before a change, taking back the later ones too. It stops at the first conflict.
    pub fn go_before(&self, system: &mut dyn PointerSystem, id: u64) -> Result<usize> {
        let _lock = self.lock()?;
        let recovered = self.recover(system)?.filter(|restored| *restored >= id);
        let later: Vec<_> = self
            .usable(system)?
            .changes
            .into_iter()
            .filter(|c| c.id >= id && c.phase == Phase::Applied)
            .collect();
        if later.last().is_none_or(|c| c.id != id) && recovered != Some(id) {
            return Err(Error::NoChange(id));
        }
        let count = later.len() + usize::from(recovered.is_some());
        later
            .into_iter()
            .try_for_each(|c| self.take_back(system, c))?;
        Ok(count)
    }

    fn take_back(&self, system: &mut dyn PointerSystem, change: Change) -> Result<()> {
        if system.read(&names(&change.after))? != change.after {
            return Err(Error::Conflict);
        }
        self.resume(system, change, None)
    }

    /// Finishes the operation that may have left live settings halfway through a change.
    fn recover(&self, system: &mut dyn PointerSystem) -> Result<Option<u64>> {
        let Some(change) = self
            .usable(system)?
            .changes
            .into_iter()
            .find(|c| c.phase.unfinished())
        else {
            return Ok(None);
        };
        let id = change.id;
        self.resume(system, change, None)?;
        Ok(Some(id))
    }

    fn resume(
        &self,
        system: &mut dyn PointerSystem,
        mut change: Change,
        reviewed: Option<&BTreeSet<String>>,
    ) -> Result<()> {
        // Nobody can choose anything else until an interrupted change is finished, so a file that has gone since
        // cannot stop it. The role gets its old value back and is written down as lost.
        let lenient = change.baseline || change.phase.unfinished();
        let now = system.read(&names(&change.before))?;
        let conflict_count = change.conflicts.len();
        for (role, before) in &change.before {
            let value = now.get(role);
            if value != Some(before) && value != change.after.get(role) {
                change.conflicts.insert(role.clone());
            }
        }
        if change.conflicts.len() != conflict_count {
            change.phase = Phase::Conflict;
            self.save(&change)?;
        }

        let target = change
            .before
            .iter()
            .filter(|(role, _)| !change.conflicts.contains(*role))
            .map(|(role, value)| (role.clone(), value.clone()))
            .collect();
        if lenient {
            missing_resources(system, &target, &mut change.lost)?;
        } else {
            system.check_resources(&present(&target, &change.lost))?;
        }

        // Keep the conflict roles in the journal even if we only restore the rest.
        change.phase = Phase::Restoring;
        self.save(&change)?;
        self.mark_active(change.id)?;
        for (role, before) in &change.before {
            if change.conflicts.contains(role) {
                continue;
            }
            let now = system.read(&[role])?;
            if now.get(role) == Some(before) {
                continue;
            }
            if now.get(role) == change.after.get(role) {
                system.write(&State::from([(role.clone(), before.clone())]))?;
            } else {
                change.conflicts.insert(role.clone());
                self.save(&change)?;
            }
        }
        let restored: State = target
            .into_iter()
            .filter(|(role, _)| !change.conflicts.contains(role))
            .collect();
        if !restored.is_empty() {
            system.announce_restoration(&restored)?;
        }
        let now = system.read(&names(&restored))?;
        let verified: State = restored
            .into_iter()
            .filter(|(role, before)| {
                if now.get(role) == Some(before) {
                    true
                } else {
                    change.conflicts.insert(role.clone());
                    false
                }
            })
            .collect();
        if !change.conflicts.is_empty() {
            change.phase = Phase::Conflict;
            self.save(&change)?;
        }
        if lenient {
            missing_resources(system, &verified, &mut change.lost)?;
        } else {
            system.check_resources(&present(&verified, &change.lost))?;
        }
        if !change.conflicts.is_empty() {
            if reviewed == Some(&change.conflicts) {
                change.phase = Phase::PartlyRestored;
                self.finish(&change)?;
                return Err(Error::PartlyRestored(
                    change.conflicts.into_iter().collect(),
                ));
            }
            return Err(Error::RestoreConflict(
                change.conflicts.into_iter().collect(),
            ));
        }
        change.phase = Phase::Undone;
        self.finish(&change)
    }
}

fn pending(
    title: &str,
    time: u64,
    before: State,
    after: State,
    last_id: u64,
    baseline: bool,
) -> Result<Change> {
    let id = last_id
        .checked_add(1)
        .ok_or(Error::TooLarge("the history ID"))?;
    Ok(Change {
        id,
        time,
        title: title.to_owned(),
        phase: Phase::Pending,
        baseline,
        before,
        after,
        conflicts: BTreeSet::new(),
        lost: BTreeSet::new(),
    })
}

impl Phase {
    pub fn unfinished(self) -> bool {
        matches!(self, Self::Pending | Self::Restoring | Self::Conflict)
    }
}

fn record_id(name: &str) -> Option<u64> {
    let id: u64 = name.strip_suffix(".json")?.parse().ok()?;
    (id != 0 && name == format!("{id:08}.json")).then_some(id)
}

fn read_record(path: &Path, max: u64) -> Option<Vec<u8>> {
    files::read_limited(path, max).ok()
}

/// The settings whose files have to be there.
fn present(state: &State, lost: &BTreeSet<String>) -> State {
    state
        .iter()
        .filter(|(role, _)| !lost.contains(*role))
        .map(|(role, value)| (role.clone(), value.clone()))
        .collect()
}

fn missing_resources(
    system: &dyn PointerSystem,
    state: &State,
    lost: &mut BTreeSet<String>,
) -> Result<()> {
    for (role, value) in state {
        match system.check_resources(&State::from([(role.clone(), value.clone())])) {
            Err(Error::MissingResource(_)) => {
                lost.insert(role.clone());
            }
            result => result?,
        }
    }
    Ok(())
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
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let staging = files::Staging::new(parent)?;
    let beside = staging.path().join("record");
    let mut file = fs::File::create_new(&beside).map_err(Error::io(&beside))?;
    file.write_all(data)
        .and_then(|()| file.sync_all())
        .map_err(Error::io(&beside))?;
    drop(file);
    fs::rename(&beside, path).map_err(Error::io(path))
}
