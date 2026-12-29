//! Packs as they are downloaded: `.zip` and `.tar`, plain or packed with gzip, bzip2 or xz. Nothing is written to the disk.

use std::io::{Cursor, Read, Write};

use crate::pack::{Files, worth_following};
use crate::{Error, Result, limits};

pub fn unpack(data: &[u8]) -> Result<Files> {
    let bad = |e: std::io::Error| Error::Pack(e.to_string());
    match data {
        [b'P', b'K', ..] => unzip(data),
        [0x1F, 0x8B, ..] => untar(&all(flate2::read::GzDecoder::new(data)).map_err(bad)?),
        [b'B', b'Z', b'h', ..] => untar(&all(bzip2::read::BzDecoder::new(data)).map_err(bad)?),
        [0xFD, b'7', b'z', b'X', b'Z', ..] => {
            let mut out = Limited(Vec::new());
            lzma_rs::xz_decompress(&mut Cursor::new(data), &mut out)
                .map_err(|e| Error::Pack(format!("{e:?}")))?;
            untar(&out.0)
        }
        _ if data.get(257..262) == Some(b"ustar") => untar(data),
        _ => Err(Error::Pack("it is not a .zip or a .tar".into())),
    }
}

/// Stops a small file that unfolds into a huge one.
struct Limited(Vec<u8>);
impl Write for Limited {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        if (self.0.len() + data.len()) as u64 > limits::PACK_BYTES {
            return Err(std::io::Error::other("the pack is over the limit"));
        }
        self.0.extend_from_slice(data);
        Ok(data.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
fn all(mut from: impl Read) -> std::io::Result<Vec<u8>> {
    let mut out = Limited(Vec::new());
    std::io::copy(&mut from, &mut out)?;
    Ok(out.0)
}

/// The path inside of the pack, or nothing if it wants to go out of it.
fn inside(path: &str) -> Option<String> {
    let mut parts = Vec::new();
    for part in path.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ if part.contains(':') => return None,
            _ => parts.push(part),
        }
    }
    (!parts.is_empty()).then(|| parts.join("/"))
}

struct Bag {
    files: Files,
    total: u64,
}
impl Bag {
    fn new() -> Self {
        Self {
            files: Files::new(),
            total: 0,
        }
    }
    /// A file that is too large is not a pointer and is left out. Too many of them is not a pack.
    fn put(&mut self, path: String, from: impl Read) -> Result<()> {
        let mut data = Vec::new();
        from.take(limits::FILE as u64 + 1)
            .read_to_end(&mut data)
            .map_err(|e| Error::Pack(e.to_string()))?;
        if data.len() > limits::FILE {
            return Ok(());
        }
        self.total += data.len() as u64;
        if self.total > limits::PACK_BYTES || self.files.len() == limits::PACK_FILES {
            return Err(Error::TooLarge("the pack"));
        }
        self.files.insert(path, data);
        Ok(())
    }
}

fn unzip(data: &[u8]) -> Result<Files> {
    let bad = |e: zip::result::ZipError| Error::Pack(e.to_string());
    let mut zip = zip::ZipArchive::new(Cursor::new(data)).map_err(bad)?;
    if zip.len() > limits::PACK_FILES * 2 {
        return Err(Error::TooLarge("the pack"));
    }
    let mut bag = Bag::new();
    for i in 0..zip.len() {
        let file = zip.by_index(i).map_err(bad)?;
        if file.is_file()
            && let Some(path) = inside(file.name())
        {
            bag.put(path, file)?;
        }
    }
    Ok(bag.files)
}

fn untar(data: &[u8]) -> Result<Files> {
    let bad = |e: std::io::Error| Error::Pack(e.to_string());
    let mut bag = Bag::new();
    let mut links = Vec::new();
    for entry in tar::Archive::new(data).entries().map_err(bad)? {
        let entry = entry.map_err(bad)?;
        let Some(path) = inside(&String::from_utf8_lossy(&entry.path_bytes())) else {
            continue;
        };
        let kind = entry.header().entry_type();
        if kind.is_file() {
            bag.put(path, entry)?;
        } else if kind.is_symlink() || kind.is_hard_link() {
            let Some(to) = entry
                .link_name_bytes()
                .map(|b| String::from_utf8_lossy(&b).into_owned())
            else {
                continue;
            };
            // A symbolic link starts in its own folder, and a hard one at the root of the archive.
            let from = path.rsplit_once('/').map_or("", |(folder, _)| folder);
            let target = if kind.is_symlink() {
                if to.starts_with('/') {
                    None
                } else {
                    inside(&format!("{from}/{to}"))
                }
            } else {
                inside(&to)
            };
            let name = path.rsplit('/').next().unwrap_or_default();
            if let Some(target) = target.filter(|_| worth_following(name)) {
                links.push((path, target));
            }
        }
    }
    // A link may lead to another one that comes later.
    for _ in 0..4 {
        let mut waiting = Vec::new();
        for (path, target) in links {
            match bag.files.get(&target).cloned() {
                Some(data) => bag.put(path, data.as_slice())?,
                None => waiting.push((path, target)),
            }
        }
        links = waiting;
    }
    Ok(bag.files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_never_leave_the_pack() {
        assert_eq!(inside("a/./b\\c.cur").as_deref(), Some("a/b/c.cur"));
        assert_eq!(inside("a/../b.cur").as_deref(), Some("b.cur"));
        for path in ["../x.cur", "a/../../x.cur", "C:\\x.cur", "", "/"] {
            assert_eq!(inside(path), None, "{path}");
        }
    }

    #[test]
    fn a_tar_brings_its_links_and_not_those_that_go_out() {
        let mut tar = tar::Builder::new(Vec::new());
        let mut add = |kind: tar::EntryType, path: &str, link: &str, data: &[u8]| {
            let mut head = tar::Header::new_gnu();
            head.set_entry_type(kind);
            head.set_size(data.len() as u64);
            head.set_mode(0o644);
            if !link.is_empty() {
                head.set_link_name(link).unwrap();
            }
            tar.append_data(&mut head, path, data).unwrap();
        };
        add(
            tar::EntryType::Symlink,
            "t/cursors/default",
            "left_ptr",
            b"",
        );
        add(
            tar::EntryType::Symlink,
            "t/cursors/pointer",
            "../../../secret",
            b"",
        );
        add(
            tar::EntryType::Symlink,
            "t/cursors/wait",
            "/etc/passwd",
            b"",
        );
        add(tar::EntryType::Regular, "t/cursors/left_ptr", "", b"Xcur");
        let plain = tar.into_inner().unwrap();
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        gz.write_all(&plain).unwrap();
        let mut bz = bzip2::write::BzEncoder::new(Vec::new(), bzip2::Compression::fast());
        bz.write_all(&plain).unwrap();
        let mut xz = Vec::new();
        lzma_rs::xz_compress(&mut plain.as_slice(), &mut xz).unwrap();
        for packed in [plain, gz.finish().unwrap(), bz.finish().unwrap(), xz] {
            let files = unpack(&packed).unwrap();
            assert_eq!(
                files.keys().collect::<Vec<_>>(),
                ["t/cursors/default", "t/cursors/left_ptr"]
            );
        }
    }

    #[test]
    fn a_bomb_is_stopped() {
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
        std::io::copy(
            &mut std::io::repeat(0).take(limits::PACK_BYTES + 1),
            &mut gz,
        )
        .unwrap();
        assert!(unpack(&gz.finish().unwrap()).is_err());
        assert!(unpack(b"hello").is_err());
        assert!(unpack(b"PK\x03\x04broken").is_err());
    }
}
