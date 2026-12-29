use std::fs;
use std::io::Read;
use std::path::Path;

use crate::{Error, Result};

/// Open only a regular file. The flags also cover a replacement between lookup and open.
pub(crate) fn open_regular(path: &Path) -> Result<fs::File> {
    let bad = || Error::Pack(format!("{} is not a regular file", path.display()));
    if !regular(&path.symlink_metadata().map_err(Error::io(path))?) {
        return Err(bad());
    }
    let mut options = fs::File::options();
    options.read(true);
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // Linux O_NOFOLLOW | O_NONBLOCK.
        #[cfg(any(target_arch = "arm", target_arch = "aarch64"))]
        const NO_FOLLOW: i32 = 0o100000;
        #[cfg(not(any(target_arch = "arm", target_arch = "aarch64")))]
        const NO_FOLLOW: i32 = 0o400000;
        options.custom_flags(NO_FOLLOW | 0o4000);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x0020_0000); // FILE_FLAG_OPEN_REPARSE_POINT
    }
    let file = options.open(path).map_err(Error::io(path))?;
    if !regular(&file.metadata().map_err(Error::io(path))?) {
        return Err(bad());
    }
    Ok(file)
}

pub(crate) fn regular(meta: &fs::Metadata) -> bool {
    meta.is_file() && !is_link(meta)
}

fn is_link(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & 0x400 != 0 // FILE_ATTRIBUTE_REPARSE_POINT
    }
    #[cfg(not(windows))]
    meta.is_symlink()
}

pub(crate) fn read_limited(path: &Path, max: u64) -> Result<Vec<u8>> {
    let file = open_regular(path)?;
    if file.metadata().map_err(Error::io(path))?.len() > max {
        return Err(Error::TooLarge("the file"));
    }
    let mut bytes = Vec::new();
    file.take(max + 1)
        .read_to_end(&mut bytes)
        .map_err(Error::io(path))?;
    if bytes.len() as u64 > max {
        return Err(Error::TooLarge("the file"));
    }
    Ok(bytes)
}
