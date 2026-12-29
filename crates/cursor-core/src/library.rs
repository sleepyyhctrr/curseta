//! The packs that the user has brought. Windows reads the files every time it starts, so they need a place that stays.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::files;
use crate::history::write_whole;
use crate::system::{State, Value};
use crate::{Error, Pack, PackInfo, Result, Role, write};

/// A pack in its place: who made it and the file of each role.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Installed {
    pub info: PackInfo,
    pub files: BTreeMap<Role, String>,
    #[serde(skip)]
    pub folder: PathBuf,
}

const CARD: &str = "pack.json";
/// The card of a pack that was taken out. Its files stay, because the history may lead back to them.
const OUT: &str = "removed.json";

pub struct Library {
    root: PathBuf,
}

impl Library {
    pub fn open(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        std::fs::create_dir_all(&root).map_err(Error::io(&root))?;
        Ok(Self { root })
    }

    /// Keeps a pack, always in the form of Windows. The folder depends on what is inside, so the same pack twice is one,
    /// and nothing that the desktop may be using is ever written over.
    pub fn add(&self, pack: &Pack) -> Result<Installed> {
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
        if card.folder.join(OUT).is_file() {
            self.restore(&card.folder)?;
        }
        // The card goes last: a folder without it is a pack that was left in the middle.
        if card.folder.join(CARD).is_file() {
            return Ok(card);
        }
        std::fs::create_dir_all(&card.folder).map_err(Error::io(&card.folder))?;
        for (name, body) in &bodies {
            write_whole(&card.folder.join(name), body)?;
        }
        if let Some(text) = &pack.license_text {
            write_whole(&card.folder.join("LICENSE.txt"), text.as_bytes())?;
        }
        write_whole(&card.folder.join(CARD), &description)?;
        Ok(card)
    }

    /// Takes a pack out of the list. It can be put back, and going back in the history to it still works.
    pub fn remove(&self, pack: &Installed) -> Result<()> {
        self.rename(&pack.folder, CARD, OUT)
    }
    /// Puts back a pack that was taken out.
    pub fn restore(&self, folder: &Path) -> Result<()> {
        self.rename(folder, OUT, CARD)
    }
    fn rename(&self, folder: &Path, from: &str, to: &str) -> Result<()> {
        if folder.parent() != Some(self.root.as_path()) {
            return Err(Error::Pack("it is not in this library".into()));
        }
        std::fs::rename(folder.join(from), folder.join(to)).map_err(Error::io(folder.join(from)))
    }

    /// A pack like `base` with one pointer of another one. The two of them stay as they were.
    pub fn mix(
        &self,
        base: &Installed,
        role: Role,
        from: &Installed,
        name: &str,
    ) -> Result<Installed> {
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
        self.add(&Pack {
            info: PackInfo {
                name: name.to_owned(),
                mixed,
                ..PackInfo::default()
            },
            pointers,
            ..Pack::default()
        })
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

    /// Reads its pointers again, to show them.
    pub fn pointers(&self) -> Result<BTreeMap<Role, crate::Pointer>> {
        self.files
            .iter()
            .map(|(role, name)| {
                let path = self.file(name)?;
                Ok((
                    *role,
                    crate::read(&files::read_limited(&path, crate::limits::FILE as u64)?)?,
                ))
            })
            .collect()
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
