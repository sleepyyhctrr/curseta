//! The packs that the user has brought. Windows reads the files every time it starts, so they need a place that stays.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::files::{self, Staging};
use crate::system::{State, Value};
use crate::{Error, Pack, PackInfo, Result, Role, write};

/// A pack in its place: who made it and the file of each role.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Installed {
    pub info: PackInfo,
    pub files: BTreeMap<Role, String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    made_here: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    original_info: Option<PackInfo>,
    #[serde(skip)]
    pub folder: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackDetails {
    pub name: String,
    pub author: Option<String>,
    pub license: Option<String>,
}

const CARD: &str = "pack.json";
/// The card of a pack that was taken out. Its files stay, because the history may lead back to them.
const OUT: &str = "removed.json";
/// Whoever prepares a pack holds this file, shared with the others. If nobody does, what is half made was abandoned.
const PREPARING: &str = ".preparing";

/// Where everything is kept. Who came when the application was called Curseta goes on with that folder: the desktop and the
/// history have paths inside of it, and moving it would break them.
pub fn home(data: &Path) -> PathBuf {
    let (now, before) = (data.join("Punterola"), data.join("Curseta"));
    if !now.exists() && before.is_dir() {
        before
    } else {
        now
    }
}

pub struct Library {
    root: PathBuf,
}

/// A library addition with its files copied to a private directory.
pub struct PreparedPack {
    card: Installed,
    bodies: Vec<(String, Vec<u8>)>,
    staging: Staging,
    preparing: std::fs::File,
}

impl PreparedPack {
    pub fn card(&self) -> &Installed {
        &self.card
    }
}

impl std::fmt::Debug for PreparedPack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PreparedPack")
            .field("card", &self.card)
            .finish_non_exhaustive()
    }
}

impl Library {
    pub fn open(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        std::fs::create_dir_all(&root).map_err(Error::io(&root))?;
        let library = Self { root };
        library.sweep();
        Ok(library)
    }

    /// Removes what was being prepared when a program died. It never waits: with another window at work, it is left
    /// for the next time.
    fn sweep(&self) {
        let abandoned = || -> Vec<PathBuf> {
            std::fs::read_dir(&self.root)
                .into_iter()
                .flatten()
                .flatten()
                .filter(|entry| entry.file_name().to_string_lossy().starts_with(".staging-"))
                .map(|entry| entry.path())
                .filter(|path| {
                    path.symlink_metadata()
                        .is_ok_and(|meta| files::directory(&meta))
                })
                .collect()
        };
        if abandoned().is_empty() {
            return;
        }
        if let Ok(alone) = self.preparing()
            && alone.try_lock().is_ok()
        {
            for folder in abandoned() {
                let _ = std::fs::remove_dir_all(folder);
            }
        }
    }

    fn preparing(&self) -> Result<std::fs::File> {
        let path = self.root.join(PREPARING);
        std::fs::File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(Error::io(&path))
    }

    /// Does something else that has to take turns with the other windows.
    pub fn locked<T>(&self, edit: impl FnOnce() -> Result<T>) -> Result<T> {
        let _lock = self.lock()?;
        edit()
    }

    /// Check that the selected card is still visible and has the same contents.
    pub fn check_visible(&self, pack: &Installed) -> Result<()> {
        if self.read_visible(&pack.folder)? == *pack {
            Ok(())
        } else {
            Err(Error::Pack("the selected pack has changed".into()))
        }
    }

    fn read_visible(&self, folder: &Path) -> Result<Installed> {
        self.check_folder(folder)?;
        let mut card: Installed = serde_json::from_slice(&files::read_limited(
            &folder.join(CARD),
            crate::limits::FILE as u64,
        )?)?;
        card.folder = folder.to_owned();
        Ok(card)
    }

    /// Saves only the display details. The original card still identifies the files for deduplication.
    pub fn edit_details(&self, pack: &Installed, details: PackDetails) -> Result<Installed> {
        let _lock = self.lock()?;
        let mut saved = self.read_visible(&pack.folder)?;
        if !saved.made_here || details.name.trim().is_empty() {
            return Err(Error::Pack("these pack details cannot be saved".into()));
        }
        if saved != *pack {
            return Err(Error::Conflict);
        }
        if saved.details() == details {
            return Ok(saved);
        }
        let original = saved
            .original_info
            .take()
            .unwrap_or_else(|| saved.info.clone());
        saved.info.name = details.name;
        saved.info.author = details.author;
        saved.info.license = details.license;
        saved.original_info = (saved.info != original).then_some(original);
        let bytes = serde_json::to_vec_pretty(&saved)?;
        if bytes.len() as u64 > crate::limits::FILE as u64 {
            return Err(Error::TooLarge("the saved pack details"));
        }
        crate::history::write_whole(&saved.folder.join(CARD), &bytes)?;
        Ok(saved)
    }

    /// Keeps a pack, always in the form of Windows. The folder depends on what is inside, so the same pack twice is one,
    /// and nothing that the desktop may be using is ever written over.
    pub fn add(&self, pack: &Pack) -> Result<Installed> {
        self.publish(pack, false).map(|(card, _)| card)
    }

    /// The slow part of [`Library::add`], which can be done away from the window. Dropping it leaves nothing behind.
    pub fn prepare_add(&self, pack: &Pack) -> Result<PreparedPack> {
        self.stage(pack, false)
    }

    pub fn commit_add(&self, prepared: PreparedPack) -> Result<Installed> {
        self.publish_staged(prepared).map(|(card, _)| card)
    }

    pub fn add_concept(
        &self,
        concept: &crate::concept::Concept,
        name: String,
    ) -> Result<Installed> {
        let pointer = concept.draw(&[32, 48, 64, 96])?;
        let pack = Pack {
            info: PackInfo {
                name,
                ..PackInfo::default()
            },
            pointers: BTreeMap::from([(concept.role, pointer)]),
            ..Pack::default()
        };
        self.publish(&pack, true).map(|(card, _)| card)
    }

    fn publish(&self, pack: &Pack, made_here: bool) -> Result<(Installed, bool)> {
        self.publish_staged(self.stage(pack, made_here)?)
    }

    fn stage(&self, pack: &Pack, made_here: bool) -> Result<PreparedPack> {
        let mut files = BTreeMap::new();
        let mut bodies = Vec::new();
        for (role, pointer) in &pack.pointers {
            let name = format!(
                "{}.{}",
                role.name(),
                if pointer.is_animated() { "ani" } else { "cur" }
            );
            bodies.push((name.clone(), write(pointer)?));
            files.insert(*role, name);
        }
        if files.is_empty() {
            return Err(Error::Pack("there are no pointers inside".into()));
        }
        let mut card = Installed {
            info: pack.info.clone(),
            files,
            made_here,
            original_info: None,
            folder: PathBuf::new(),
        };
        let description = serde_json::to_vec_pretty(&card)?;
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for byte in bodies.iter().flat_map(|(_, b)| b).chain(&description) {
            hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
        }
        card.folder = self
            .root
            .join(format!("{}-{hash:016x}", slug(&pack.info.name)));
        let preparing = self.preparing()?;
        preparing
            .lock_shared()
            .map_err(Error::io(self.root.join(PREPARING)))?;
        let staging = Staging::new(&self.root)?;
        for (name, body) in &bodies {
            write_new(&staging.path().join(name), body)?;
        }
        if let Some(text) = &pack.license_text {
            write_new(&staging.path().join("LICENSE.txt"), text.as_bytes())?;
        }
        write_new(&staging.path().join(CARD), &description)?;
        Ok(PreparedPack {
            card,
            bodies,
            staging,
            preparing,
        })
    }

    fn publish_staged(&self, prepared: PreparedPack) -> Result<(Installed, bool)> {
        let PreparedPack {
            card,
            bodies,
            staging,
            preparing: _preparing,
        } = prepared;
        if card.folder.parent() != Some(self.root.as_path()) {
            return Err(Error::Pack("it is not in this library".into()));
        }
        let _lock = self.lock()?;
        match card.folder.symlink_metadata() {
            Ok(meta) if files::directory(&meta) => {
                let shown = card.folder.join(CARD).symlink_metadata().is_ok();
                let file = card.folder.join(if shown { CARD } else { OUT });
                let mut existing: Installed = serde_json::from_slice(&files::read_limited(
                    &file,
                    crate::limits::FILE as u64,
                )?)?;
                if existing.files != card.files
                    || existing.made_here != card.made_here
                    || existing.original_info.as_ref().unwrap_or(&existing.info) != &card.info
                {
                    return Err(Error::Pack("another pack has this folder".into()));
                }
                for (name, body) in &bodies {
                    let file = card.file(name)?;
                    if files::read_limited(&file, crate::limits::FILE as u64)? != *body {
                        return Err(Error::Pack("another cursor has this file".into()));
                    }
                }
                if !shown {
                    self.rename(&card.folder, OUT, CARD)?;
                }
                existing.folder = card.folder;
                return Ok((existing, !shown));
            }
            Ok(_) => return Err(Error::Pack("another file has this name".into())),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(Error::io(&card.folder)(error)),
        }

        staging.publish(&card.folder)?;
        Ok((card, true))
    }

    /// Takes a pack out of the list. It can be put back, and going back in the history to it still works.
    pub fn remove(&self, pack: &Installed) -> Result<()> {
        self.remove_if_unused(&pack.folder, || Ok(false))
    }

    pub fn remove_if_unused(
        &self,
        folder: &Path,
        in_use: impl FnOnce() -> Result<bool>,
    ) -> Result<()> {
        self.exchange(Some(folder), None, in_use)
    }

    /// Show the previous card and hide the new one. Retrying completes either step if it already ran.
    pub fn exchange(
        &self,
        hide: Option<&Path>,
        show: Option<&Path>,
        in_use: impl FnOnce() -> Result<bool>,
    ) -> Result<()> {
        let _lock = self.lock()?;
        if hide.is_some() && in_use()? {
            return Err(Error::PackInUse);
        }
        if let Some(show) = show {
            self.rename(show, OUT, CARD)?;
        }
        if let Some(hide) = hide {
            self.rename(hide, CARD, OUT)?;
        }
        Ok(())
    }

    /// Puts back a pack that was taken out.
    pub fn restore(&self, folder: &Path) -> Result<()> {
        self.exchange(None, Some(folder), || Ok(false))
    }

    fn lock(&self) -> Result<std::fs::File> {
        files::lock(&self.root.join(".lock"))
    }

    fn check_folder(&self, folder: &Path) -> Result<()> {
        if folder.parent() != Some(self.root.as_path())
            || !folder
                .symlink_metadata()
                .is_ok_and(|meta| files::directory(&meta))
        {
            return Err(Error::Pack("it is not in this library".into()));
        }
        Ok(())
    }

    fn rename(&self, folder: &Path, from: &str, to: &str) -> Result<()> {
        self.check_folder(folder)?;
        let from = folder.join(from);
        let to = folder.join(to);
        match from.symlink_metadata() {
            Ok(meta) if files::regular(&meta) => {
                files::rename_new(&from, &to).map_err(Error::io(from))
            }
            Err(error)
                if error.kind() == std::io::ErrorKind::NotFound
                    && to
                        .symlink_metadata()
                        .is_ok_and(|meta| files::regular(&meta)) =>
            {
                Ok(())
            }
            _ => Err(Error::MissingResource(from)),
        }
    }

    /// A pack like `base` with one pointer of another one. The two of them stay as they were.
    pub fn mix(
        &self,
        base: &Installed,
        role: Role,
        from: &Installed,
        name: &str,
    ) -> Result<Installed> {
        self.mix_for_exchange(base, role, from, name)
            .map(|(card, _)| card)
    }

    pub fn mix_for_exchange(
        &self,
        base: &Installed,
        role: Role,
        from: &Installed,
        name: &str,
    ) -> Result<(Installed, bool)> {
        let pointer = from
            .pointer(role)
            .ok_or_else(|| Error::Pack(format!("it has no {}", role.name())))?;
        let mut pointers = base.pointers()?;
        let mut mixed: BTreeMap<_, _> = pointers
            .keys()
            .map(|r| (*r, base.info.credit(*r)))
            .collect();
        mixed.insert(role, from.info.credit(role));
        pointers.insert(role, pointer);
        let own_mix = base.made_here && !base.info.mixed.is_empty();
        self.publish(
            &Pack {
                info: PackInfo {
                    name: name.to_owned(),
                    mixed,
                    author: own_mix.then(|| base.info.author.clone()).flatten(),
                    license: own_mix.then(|| base.info.license.clone()).flatten(),
                    ..PackInfo::default()
                },
                pointers,
                ..Pack::default()
            },
            true,
        )
    }

    /// The packs that there are, by name. A folder that cannot be understood is left alone and not shown.
    pub fn list(&self) -> Result<Vec<Installed>> {
        let mut packs = Vec::new();
        for entry in std::fs::read_dir(&self.root).map_err(Error::io(&self.root))? {
            let entry = entry.map_err(Error::io(&self.root))?;
            if !entry
                .path()
                .symlink_metadata()
                .is_ok_and(|meta| files::directory(&meta))
                || entry.file_name().to_string_lossy().starts_with(".staging-")
            {
                continue;
            }
            let folder = entry.path();
            if let Some(mut pack) =
                files::read_limited(&folder.join(CARD), crate::limits::FILE as u64)
                    .ok()
                    .and_then(|d| serde_json::from_slice::<Installed>(&d).ok())
                && !pack.files.is_empty()
                && pack.files.values().all(|f| normal_name(f))
            {
                pack.folder = folder;
                packs.push(pack);
            }
        }
        packs.sort_by_cached_key(|p| (plain(&p.info.name), p.folder.clone()));
        Ok(packs)
    }
}

impl Installed {
    /// Old library cards carry no archive checksum. Compare the stored cursors directly.
    pub fn has_contents(&self, pack: &Pack) -> bool {
        self.files.len() == pack.pointers.len()
            && pack.pointers.iter().all(|(role, pointer)| {
                self.files.get(role).is_some_and(|name| {
                    self.file(name)
                        .and_then(|path| files::read_limited(&path, crate::limits::FILE as u64))
                        .ok()
                        .zip(write(pointer).ok())
                        .is_some_and(|(saved, original)| saved == original)
                })
            })
    }

    pub fn made_here(&self) -> bool {
        self.made_here
    }

    pub fn details(&self) -> PackDetails {
        PackDetails {
            name: self.info.name.clone(),
            author: self.info.author.clone(),
            license: self.info.license.clone(),
        }
    }

    /// Reads the card of an existing pack, including a card kept for history.
    pub fn read_saved(folder: &Path) -> Result<Self> {
        if !folder
            .symlink_metadata()
            .is_ok_and(|meta| files::directory(&meta))
        {
            return Err(Error::MissingResource(folder.to_path_buf()));
        }
        let visible = folder.join(CARD);
        let card = match files::read_limited(&visible, crate::limits::FILE as u64) {
            Err(Error::Io { source, .. }) if source.kind() == std::io::ErrorKind::NotFound => {
                files::read_limited(&folder.join(OUT), crate::limits::FILE as u64)?
            }
            result => result?,
        };
        let mut saved: Self = serde_json::from_slice(&card)?;
        if saved.files.is_empty() || !saved.files.values().all(|name| normal_name(name)) {
            return Err(Error::Pack(
                "invalid cursor file names in the saved card".into(),
            ));
        }
        saved.folder = folder.to_path_buf();
        Ok(saved)
    }

    fn file(&self, name: &str) -> Result<PathBuf> {
        let path = self.file_path(name)?;
        if !self
            .folder
            .symlink_metadata()
            .is_ok_and(|m| files::directory(&m))
            || !path.symlink_metadata().is_ok_and(|m| files::regular(&m))
        {
            return Err(Error::MissingResource(path));
        }
        Ok(path)
    }

    fn file_path(&self, name: &str) -> Result<PathBuf> {
        if !normal_name(name) {
            return Err(Error::Pack("invalid cursor file name".into()));
        }
        Ok(self.folder.join(name))
    }

    /// Reads one of its pointers, or nothing if it is not there or cannot be read.
    pub fn pointer(&self, role: Role) -> Option<crate::Pointer> {
        let path = self.file(self.files.get(&role)?).ok()?;
        crate::read(&files::read_limited(&path, crate::limits::FILE as u64).ok()?).ok()
    }

    /// The first moment of one of its pointers. The rest are checked too, one by one and without keeping them.
    pub fn first_moment(&self, role: Role) -> Option<crate::Pointer> {
        let path = self.file(self.files.get(&role)?).ok()?;
        crate::read_first(&files::read_limited(&path, crate::limits::FILE as u64).ok()?).ok()
    }

    /// Reads its pointers again, to show them.
    pub fn pointers(&self) -> Result<BTreeMap<Role, crate::Pointer>> {
        let files: Vec<_> = self.files.iter().collect();
        crate::together::try_together(&files, |(role, name)| {
            let path = self.file(name)?;
            Ok((
                **role,
                crate::read(&files::read_limited(&path, crate::limits::FILE as u64)?)?,
            ))
        })
        .map(|pointers| pointers.into_iter().collect())
    }

    /// What Windows has to have for this pack. A role that the pack does not bring gets the one of Windows, so that two packs
    /// never mix. The size that the user chose in Accessibility is not touched.
    pub fn windows_state(&self) -> Result<State> {
        self.windows_state_with(|name| self.file(name))
    }

    /// The expected values for identifying a pack in use, including a cursor that disappeared.
    pub fn windows_state_for_lookup(&self) -> Result<State> {
        self.windows_state_with(|name| self.file_path(name))
    }

    fn windows_state_with(&self, file: impl Fn(&str) -> Result<PathBuf>) -> Result<State> {
        let mut state = State::new();
        for role in Role::ALL {
            let value = match self.files.get(&role) {
                Some(name) => Value::Text(
                    file(name)?
                        .into_os_string()
                        .into_string()
                        .map_err(|_| Error::Pack("a path that is not text".into()))?,
                ),
                None => match role.windows_file() {
                    Some(file) => Value::Expand(format!(r"%SystemRoot%\cursors\{file}")),
                    None => Value::Text(String::new()),
                },
            };
            state.insert(role.name().to_owned(), value);
        }
        // Without a scheme, which is what Windows itself writes when pointers are chosen one by one.
        state.insert(String::new(), Value::Text(String::new()));
        state.insert("Scheme Source".to_owned(), Value::Number(0));
        Ok(state)
    }
}

fn normal_name(name: &str) -> bool {
    !name.contains(['/', '\\', ':'])
        && matches!(
            Path::new(name).components().next(),
            Some(std::path::Component::Normal(_))
        )
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    let mut file = std::fs::File::create_new(path).map_err(Error::io(path))?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(Error::io(path))
}

/// To sort by name as people do, without minding capitals or the accents of the languages around here.
fn plain(name: &str) -> String {
    name.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            _ => c,
        })
        .collect()
}

/// A name for a folder that every system accepts.
fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars().flat_map(char::to_lowercase).take(48) {
        if c.is_ascii_alphanumeric() {
            out.push(c)
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-')
        }
    }
    let out = out.trim_end_matches('-');
    if out.is_empty() {
        "pack".to_owned()
    } else {
        out.to_owned()
    }
}
