//! Packs as they are downloaded: `.zip` and `.tar`, plain or packed with gzip, bzip2 or xz. Nothing is written to the disk.

use std::io::{Cursor, Read};

use crate::image::Bytes;
use crate::import::ImportBudget;
use crate::pack::{Files, worth_following};
use crate::{Error, Result, limits};

pub fn unpack(data: &[u8]) -> Result<Files> {
    let mut budget = ImportBudget::default();
    budget.bytes(data.len() as u64)?;
    unpack_with(data, &mut budget)
}

pub(crate) fn unpack_with(data: &[u8], budget: &mut ImportBudget) -> Result<Files> {
    let plain = match data {
        [b'P', b'K', ..] => return unzip(data, budget),
        [0x1F, 0x8B, ..] => all(flate2::read::GzDecoder::new(data), budget)?,
        [b'B', b'Z', b'h', ..] => all(bzip2::read::BzDecoder::new(data), budget)?,
        [0xFD, b'7', b'z', b'X', b'Z', ..] => {
            // A streaming decoder bounds its dictionary as well as the bytes it produces.
            all(
                lzma_rust2::XzReader::new_mem_limit(data, true, 96 * 1024),
                budget,
            )?
        }
        _ if data.get(257..262) == Some(b"ustar") => return untar(data, budget),
        _ => return Err(Error::Pack("it is not a .zip or a .tar".into())),
    };
    untar(&plain, budget)
}

/// Stops a small file that unfolds into a huge one.
fn all(from: impl Read, budget: &mut ImportBudget) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    from.take(budget.remaining() + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| Error::Pack(error.to_string()))?;
    budget.bytes(bytes.len() as u64)?;
    Ok(bytes)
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

struct Bag<'a> {
    files: Files,
    budget: &'a mut ImportBudget,
}

impl Bag<'_> {
    fn put(&mut self, path: String, from: impl Read, size: u64) -> Result<()> {
        if size > limits::FILE as u64 {
            return Ok(());
        }
        self.budget.bytes(path.len() as u64)?;
        let max = self.budget.remaining().min(limits::FILE as u64);
        let mut data = Vec::new();
        from.take(max + 1)
            .read_to_end(&mut data)
            .map_err(|e| Error::Pack(e.to_string()))?;
        self.budget.bytes(data.len() as u64)?;
        if data.len() > limits::FILE {
            return Err(Error::TooLarge("the file"));
        }
        self.insert(path, data)
    }

    fn insert(&mut self, path: String, data: Vec<u8>) -> Result<()> {
        if self.files.len() == limits::PACK_FILES && !self.files.contains_key(&path) {
            return Err(Error::TooLarge("the pack"));
        }
        self.files.insert(path, data);
        Ok(())
    }
}

fn unzip(data: &[u8], budget: &mut ImportBudget) -> Result<Files> {
    let bad = |e: zip::result::ZipError| Error::Pack(e.to_string());
    check_zip_counts(data)?;
    let mut zip = zip::ZipArchive::new(Cursor::new(data)).map_err(bad)?;
    budget.entries(zip.len())?;
    let mut bag = Bag {
        files: Files::new(),
        budget,
    };
    for i in 0..zip.len() {
        let file = zip.by_index(i).map_err(bad)?;
        if file.is_file()
            && let Some(path) = inside(file.name())
        {
            let size = file.size();
            bag.put(path, file, size)?;
        }
    }
    Ok(bag.files)
}

/// The ZIP reader allocates its index using the count in the footer. Check both kinds of footer,
/// including earlier candidates the reader can try if the last directory is damaged.
fn check_zip_counts(data: &[u8]) -> Result<()> {
    let b = Bytes(data);
    let allowed = (limits::PACK_FILES * 2) as u64;
    let mut candidates = 0;
    for (offset, signature) in data.windows(4).enumerate() {
        match signature {
            b"PK\x05\x06" if offset + 22 <= data.len() => {
                let comment = usize::from(b.u16(offset + 20)?);
                if offset + 22 + comment <= data.len()
                    && ((u64::from(b.u16(offset + 10)?) > allowed
                        && b.u16(offset + 10)? != u16::MAX)
                        || (b.u32(offset + 12)? > 8 * 1024 * 1024
                            && b.u32(offset + 12)? != u32::MAX))
                {
                    return Err(Error::TooLarge("the ZIP directory"));
                }
            }
            b"PK\x06\x06" if offset + 56 <= data.len() => {
                let field = |at| -> Result<u64> {
                    Ok(u64::from(b.u32(offset + at)?) | (u64::from(b.u32(offset + at + 4)?) << 32))
                };
                if let Some(locator) = field(4)?
                    .checked_add((offset + 12) as u64)
                    .and_then(|pos| usize::try_from(pos).ok())
                    && locator.checked_add(20).is_some_and(|end| end <= data.len())
                    && data.get(locator..locator + 4) == Some(b"PK\x06\x07")
                    && (locator - offset > 64 * 1024
                        || field(32)? > allowed
                        || field(40)? > 8 * 1024 * 1024)
                {
                    return Err(Error::TooLarge("the ZIP directory"));
                }
            }
            _ => continue,
        }
        candidates += 1;
        if candidates > 32 {
            return Err(Error::TooLarge("the ZIP footer count"));
        }
    }
    Ok(())
}

fn untar(data: &[u8], budget: &mut ImportBudget) -> Result<Files> {
    let bad = |e: std::io::Error| Error::Pack(e.to_string());
    // Count extension headers too, before the normal reader resolves long names and links.
    for entry in tar::Archive::new(data).entries().map_err(bad)?.raw(true) {
        let entry = entry.map_err(bad)?;
        budget.entries(1)?;
        let kind = entry.header().entry_type();
        if (kind.is_gnu_longname() || kind.is_gnu_longlink() || kind.is_pax_local_extensions())
            && entry.size() > 64 * 1024
        {
            return Err(Error::TooLarge("the TAR entry metadata"));
        }
    }
    let mut bag = Bag {
        files: Files::new(),
        budget,
    };
    let mut links = Vec::new();
    for entry in tar::Archive::new(data).entries().map_err(bad)? {
        let entry = entry.map_err(bad)?;
        let Some(path) = inside(&String::from_utf8_lossy(&entry.path_bytes())) else {
            continue;
        };
        let kind = entry.header().entry_type();
        if kind.is_file() {
            let size = entry.size();
            bag.put(path, entry, size)?;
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
                bag.budget.bytes((path.len() + target.len()) as u64)?;
                links.push((path, target));
            }
        }
    }
    // A link may lead to another one that comes later.
    for _ in 0..4 {
        let mut waiting = Vec::new();
        for (path, target) in links {
            match bag.files.get(&target) {
                Some(data) => {
                    bag.budget.bytes(data.len() as u64)?;
                    let copy = data.clone();
                    bag.insert(path, copy)?;
                }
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
    use std::io::Write;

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
        let mut xz =
            lzma_rust2::XzWriter::new(Vec::new(), lzma_rust2::XzOptions::with_preset(1)).unwrap();
        xz.write_all(&plain).unwrap();
        for packed in [
            plain,
            gz.finish().unwrap(),
            bz.finish().unwrap(),
            xz.finish().unwrap(),
        ] {
            let files = unpack(&packed).unwrap();
            assert_eq!(
                files.keys().collect::<Vec<_>>(),
                ["t/cursors/default", "t/cursors/left_ptr"]
            );
        }
    }

    #[test]
    fn xz_expansion_uses_the_remaining_import_budget() {
        let mut encoder =
            lzma_rust2::XzWriter::new(Vec::new(), lzma_rust2::XzOptions::with_preset(1)).unwrap();
        encoder.write_all(&[0; 4096]).unwrap();
        let data = encoder.finish().unwrap();
        let mut budget = ImportBudget::default();
        budget.bytes(limits::PACK_BYTES - 1024).unwrap();
        assert!(matches!(
            unpack_with(&data, &mut budget),
            Err(Error::TooLarge("the pack"))
        ));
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
