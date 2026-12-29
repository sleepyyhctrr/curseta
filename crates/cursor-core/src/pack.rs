use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{Error, Pointer, Result, Role, inf, limits, read};

/// Who made a pack and under which conditions. Unknown is said as unknown, never guessed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackInfo {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// An SPDX name, such as `GPL-3.0-only`, or the words of the author.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// In a mixture, where each pointer comes from. The credit of an author is not lost by putting two packs together.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub mixed: BTreeMap<Role, Credit>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credit {
    pub pack: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
}

impl PackInfo {
    /// Whose is one of its pointers.
    pub fn credit(&self, role: Role) -> Credit {
        self.mixed.get(&role).cloned().unwrap_or_else(|| Credit {
            pack: self.name.clone(),
            author: self.author.clone(),
            license: self.license.clone(),
        })
    }
}

/// The pointers of a pack that can be used, and the files that could not be read.
#[derive(Clone, Debug, Default)]
pub struct Pack {
    pub info: PackInfo,
    pub pointers: BTreeMap<Role, Pointer>,
    /// The text of the licence that came inside, to show it and to keep it with the files.
    pub license_text: Option<String>,
    pub problems: Vec<(String, String)>,
}

/// The files of a pack by their path inside of it, with `/`. It does not matter where they come from.
pub type Files = BTreeMap<String, Vec<u8>>;

fn name_of(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}
fn stem_of(name: &str) -> &str {
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

/// The folder of a Linux theme is the one that has `cursors` inside.
fn theme_root(folder: &str) -> &str {
    if name_of(folder) == "cursors" {
        folder_of(folder)
    } else {
        folder
    }
}
fn theme_of<'a>(folder: &str, all: &'a Files) -> Option<&'a [u8]> {
    let at = |name: &str| {
        if folder.is_empty() {
            name.to_owned()
        } else {
            format!("{folder}/{name}")
        }
    };
    all.get(&at("index.theme"))
        .or_else(|| all.get(&at("cursor.theme")))
        .map(Vec::as_slice)
}
fn line_of(theme: &[u8], key: &str) -> Option<String> {
    let text = String::from_utf8_lossy(theme);
    let value = text
        .lines()
        .find_map(|l| l.trim().strip_prefix(key)?.trim_start().strip_prefix('='))?;
    Some(value.trim().to_owned()).filter(|v| !v.is_empty())
}

/// A Linux theme repeats each drawing under a dozen names. Only the links that say something are worth it.
pub(crate) fn worth_following(name: &str) -> bool {
    Role::guess(name, true)
        .or_else(|| Role::guess(stem_of(name), false))
        .is_some()
}

impl Pack {
    /// Opens what the user has: the file as it was downloaded, or a folder.
    pub fn open(path: &Path) -> Result<Vec<Self>> {
        if path.is_dir() {
            return Self::open_folder(path);
        }
        let size = path.metadata().map_err(Error::io(path))?.len();
        if size > limits::PACK_BYTES {
            return Err(Error::TooLarge("the pack"));
        }
        let mut packs = Self::find(&crate::archive::unpack(
            &std::fs::read(path).map_err(Error::io(path))?,
        )?)?;
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        Self::name_after(
            &mut packs,
            name.split(".tar.")
                .next()
                .map_or(name, |n| if n == name { stem_of(n) } else { n }),
        );
        Ok(packs)
    }

    fn name_after(packs: &mut [Self], name: &str) {
        if !name.is_empty() {
            packs
                .iter_mut()
                .filter(|p| p.info.name == "Pack")
                .for_each(|p| p.info.name = name.to_owned());
        }
    }

    /// Finds the packs that there are in some files. A download often brings several sizes or colours, each one in its folder.
    pub fn find(files: &Files) -> Result<Vec<Self>> {
        if files.len() > limits::PACK_FILES
            || files.values().map(|f| f.len() as u64).sum::<u64>() > limits::PACK_BYTES
        {
            return Err(Error::TooLarge("the pack"));
        }
        let mut folders: BTreeMap<&str, Vec<(&str, &[u8])>> = BTreeMap::new();
        for (path, data) in files {
            folders
                .entry(folder_of(path))
                .or_default()
                .push((name_of(path), data));
        }
        let mut packs: Vec<Self> = Vec::new();
        let mut themes: Vec<(&str, Option<String>)> = Vec::new();
        for (folder, inside) in &folders {
            if let Some(pack) = Self::from_folder(folder, inside, files) {
                packs.push(pack);
                let root = theme_root(folder);
                themes.push((
                    name_of(root),
                    theme_of(root, files).and_then(|t| line_of(t, "Inherits")),
                ));
            }
        }
        // A Linux theme may only bring what is different from another one that comes with it.
        for i in 0..packs.len() {
            let (mut from, mut left) = (i, 4);
            while let Some(parent) = themes[from]
                .1
                .as_deref()
                .and_then(|p| themes.iter().position(|(n, _)| *n == p))
            {
                if left == 0 || parent == i {
                    break;
                }
                let missing: Vec<_> = packs[parent]
                    .pointers
                    .iter()
                    .filter(|(r, _)| !packs[i].pointers.contains_key(r))
                    .map(|(r, p)| (*r, p.clone()))
                    .collect();
                packs[i].pointers.extend(missing);
                (from, left) = (parent, left - 1);
            }
        }
        if packs.is_empty() {
            Err(Error::Pack("there are no pointers inside".into()))
        } else {
            Ok(packs)
        }
    }

    fn from_folder(folder: &str, inside: &[(&str, &[u8])], all: &Files) -> Option<Self> {
        let linux = inside.iter().any(|(_, data)| data.starts_with(b"Xcur"));
        let find = |name: &str| {
            inside
                .iter()
                .find(|(n, _)| n.eq_ignore_ascii_case(name))
                .map(|(n, data)| (*n, *data))
        };
        let scheme = inside
            .iter()
            .filter(|(n, _)| n.to_lowercase().ends_with(".inf"))
            .map(|(_, data)| inf::read(data))
            .max_by_key(|s| s.files.len())
            .unwrap_or_default();

        let mut chosen: BTreeMap<Role, (usize, &str, &[u8])> = BTreeMap::new();
        for (name, data) in inside {
            let lower = name.to_lowercase();
            if !(linux && data.starts_with(b"Xcur")
                || lower.ends_with(".cur")
                || lower.ends_with(".ani"))
            {
                continue;
            }
            // What the author says comes first, and the names are only for what is missing.
            let stem = if linux { name } else { stem_of(name) };
            if let Some((role, rank)) = Role::guess(stem, linux) {
                let better = chosen.get(&role).is_none_or(|(kept, ..)| rank < *kept);
                if better {
                    chosen.insert(role, (rank, name, data));
                }
            }
        }
        for (role, name) in &scheme.files {
            if let Some((name, data)) = find(name) {
                chosen.insert(*role, (0, name, data));
            }
        }

        let mut pack = Self::default();
        for (role, (_, name, data)) in chosen {
            match read(data) {
                Ok(pointer) => {
                    pack.pointers.insert(role, pointer);
                }
                Err(error) => pack.problems.push((name.to_owned(), error.to_string())),
            }
        }
        if pack.pointers.is_empty() {
            return None;
        }
        pack.describe(folder, scheme.name, all);
        Some(pack)
    }

    /// The description may be beside the pointers or in the folders above them, and the closest one wins.
    fn describe(&mut self, folder: &str, scheme: Option<String>, all: &Files) {
        let mut above = Some(folder);
        let mut theme = None;
        while let Some(here) = above {
            let at = |name: &str| {
                if here.is_empty() {
                    name.to_owned()
                } else {
                    format!("{here}/{name}")
                }
            };
            if let Some(own) = all
                .get(&at("curseta.json"))
                .and_then(|d| serde_json::from_slice::<PackInfo>(d).ok())
            {
                self.info = own;
            }
            if let Some(found) = theme_of(here, all).filter(|_| theme.is_none()) {
                theme = line_of(found, "Name");
                if self.info.author.is_none() {
                    self.info.author = line_of(found, "Author");
                }
            }
            if self.license_text.is_none() {
                self.license_text = [
                    "LICENSE",
                    "LICENSE.txt",
                    "LICENSE.md",
                    "COPYING",
                    "COPYING.txt",
                ]
                .iter()
                .find_map(|n| all.get(&at(n)))
                .filter(|d| d.len() < 256 * 1024)
                .map(|d| String::from_utf8_lossy(d).into_owned());
            }
            above = (!here.is_empty()).then(|| folder_of(here));
        }
        if self.info.license.is_none() {
            self.info.license = self
                .license_text
                .as_deref()
                .and_then(known_license)
                .map(str::to_owned);
        }
        if self.info.name.trim().is_empty() {
            self.info.name = scheme
                .or(theme)
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| match name_of(theme_root(folder)) {
                    "" => "Pack".into(),
                    n => n.into(),
                });
        }
    }

    /// Reads a folder. Links are followed only while they stay inside, because Linux themes are full of them.
    pub fn open_folder(root: &Path) -> Result<Vec<Self>> {
        let root = root.canonicalize().map_err(Error::io(root))?;
        let (mut files, mut total) = (Files::new(), 0u64);
        let mut pending = vec![(root.clone(), String::new(), 0)];
        while let Some((folder, prefix, depth)) = pending.pop() {
            for entry in std::fs::read_dir(&folder).map_err(Error::io(&folder))? {
                let entry = entry.map_err(Error::io(&folder))?;
                let Ok(name) = entry.file_name().into_string() else {
                    continue;
                };
                let Ok(real) = entry.path().canonicalize() else {
                    continue;
                };
                if !real.starts_with(&root) {
                    continue;
                }
                let inside = format!("{prefix}{name}");
                let is_link = entry
                    .file_type()
                    .map_err(Error::io(entry.path()))?
                    .is_symlink();
                if real.is_dir() {
                    if !is_link && depth < 6 {
                        pending.push((real, inside + "/", depth + 1));
                    }
                    continue;
                }
                if is_link && !worth_following(&name) {
                    continue;
                }
                let size = real.metadata().map_err(Error::io(&real))?.len();
                if size > limits::FILE as u64 {
                    continue;
                }
                total += size;
                if total > limits::PACK_BYTES || files.len() == limits::PACK_FILES {
                    return Err(Error::TooLarge("the pack"));
                }
                files.insert(inside, std::fs::read(&real).map_err(Error::io(&real))?);
            }
        }
        let mut packs = Self::find(&files)?;
        Self::name_after(
            &mut packs,
            root.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default(),
        );
        Ok(packs)
    }
}

/// Only the ones that say their name at the top. Anything else is for the user to read.
fn known_license(text: &str) -> Option<&'static str> {
    let top: String = text
        .chars()
        .take(600)
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let has = |s: &str| top.contains(s);
    if has("gnu lesser general public license") {
        return if has("version 3") {
            Some("LGPL-3.0")
        } else {
            Some("LGPL")
        };
    }
    if has("gnu general public license") {
        return if has("version 3") {
            Some("GPL-3.0")
        } else if has("version 2") {
            Some("GPL-2.0")
        } else {
            None
        };
    }
    if has("attribution-sharealike 4.0") {
        return Some("CC-BY-SA-4.0");
    }
    if has("attribution-noncommercial") {
        return Some("CC-BY-NC");
    }
    if has("mit license") {
        return Some("MIT");
    }
    None
}
