//! The packs that come with Punterola, ready to use. Each one keeps its author, its licence and where it was taken from.
//!
//! They are files next to the program, not part of it: `index.json`, one archive and one picture for each pack, and the text
//! of every licence. `scripts/packs.py` prepares them. Without that folder the program works the same, with nothing included.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::catalogue::Style;
use crate::{Error, Pack, Result, Role, files, limits};

/// The pointers of the picture of a pack, from left to right, each in a square of [`FACE`] pixels.
pub const FACES: [Role; 5] = [
    Role::Arrow,
    Role::Hand,
    Role::IBeam,
    Role::Wait,
    Role::SizeNWSE,
];
pub const FACE: u32 = 96;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Included {
    /// Lower case letters, digits and hyphens. It names the files.
    pub id: String,
    /// The packs that only change in colour or shape share their family.
    pub family: String,
    pub variant: String,
    pub author: String,
    /// An SPDX name.
    pub license: String,
    pub page: String,
    /// The exact file that it was made from.
    pub source: String,
    pub source_sha256: String,
    pub style: Style,
    /// Its main colour, as `#rrggbb`.
    pub swatch: String,
    /// The checksum of its archive.
    pub sha256: String,
}

impl Included {
    pub fn name(&self) -> String {
        format!("{} {}", self.family, self.variant)
            .trim_end()
            .to_owned()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Index {
    format: u32,
    packs: Vec<Included>,
}

#[derive(Clone, Debug, Default)]
pub struct Collection {
    root: PathBuf,
    packs: Vec<Included>,
}

impl Collection {
    /// Where the packages leave it: beside the program, or in `share/punterola` on Linux.
    pub fn of_the_program(program: &Path) -> Self {
        let Some(folder) = program.parent() else {
            return Self::default();
        };
        [
            folder.join("packs"),
            folder.join("../share/punterola/packs"),
        ]
        .iter()
        .find_map(|root| Self::open(root).ok())
        .unwrap_or_default()
    }

    pub fn open(root: &Path) -> Result<Self> {
        let index: Index = serde_json::from_slice(&files::read_limited(
            &root.join("index.json"),
            limits::FILE as u64,
        )?)?;
        if index.format != 1 {
            return Err(Error::Pack("a collection of another version".into()));
        }
        if index.packs.iter().any(|p| !is_id(&p.id)) {
            return Err(Error::Pack("an invalid name in the collection".into()));
        }
        if index.packs.iter().any(|p| swatch_rgb(&p.swatch).is_none()) {
            return Err(Error::Pack("an invalid colour in the collection".into()));
        }
        Ok(Self {
            root: root.to_owned(),
            packs: index.packs,
        })
    }

    /// In the order of the index, with every family together.
    pub fn packs(&self) -> &[Included] {
        &self.packs
    }

    /// A PNG with the pointers of [`FACES`] in a row.
    pub fn picture(&self, pack: &Included) -> Result<Vec<u8>> {
        self.read(&pack.id, "png")
    }

    /// The pack itself, once its checksum is right. The library keeps it as any other.
    pub fn pack(&self, pack: &Included) -> Result<Pack> {
        let data = self.read(&pack.id, "tar.xz")?;
        let sum: String = Sha256::digest(&data)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        if sum != pack.sha256 {
            return Err(Error::Pack("a damaged included pack".into()));
        }
        let mut found = Pack::find(&crate::archive::unpack(&data)?)?;
        if found.len() != 1 {
            return Err(Error::Pack("an included pack has to be one".into()));
        }
        let mut one = found.remove(0);
        one.info.name = pack.name();
        one.info.author = Some(pack.author.clone());
        one.info.license = Some(pack.license.clone());
        one.info.source = Some(pack.page.clone());
        Ok(one)
    }

    fn read(&self, id: &str, kind: &str) -> Result<Vec<u8>> {
        if !is_id(id) {
            return Err(Error::Pack("an invalid name in the collection".into()));
        }
        files::read_limited(&self.root.join(format!("{id}.{kind}")), limits::FILE as u64)
    }
}

/// The colour of `#rrggbb`, and nothing for any other text.
pub fn swatch_rgb(swatch: &str) -> Option<[u8; 3]> {
    let hex = swatch.strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let rgb = u32::from_str_radix(hex, 16).ok()?.to_be_bytes();
    Some([rgb[1], rgb[2], rgb[3]])
}

fn is_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}
