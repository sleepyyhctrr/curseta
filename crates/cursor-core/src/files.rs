use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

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

pub(crate) fn directory(meta: &fs::Metadata) -> bool {
    meta.is_dir() && !is_link(meta)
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

pub fn read_limited(path: &Path, max: u64) -> Result<Vec<u8>> {
    let file = open_regular(path)?;
    if file.metadata().map_err(Error::io(path))?.len() > max {
        return Err(Error::TooLarge("the file"));
    }
    let mut bytes = Vec::new();
    file.take(max.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(Error::io(path))?;
    if bytes.len() as u64 > max {
        return Err(Error::TooLarge("the file"));
    }
    Ok(bytes)
}

pub(crate) fn lock(path: &Path) -> Result<fs::File> {
    let file = fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .map_err(Error::io(path))?;
    file.lock().map_err(Error::io(path))?;
    Ok(file)
}

pub struct Staging(PathBuf);

impl Staging {
    pub fn new(parent: &Path) -> Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let next = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!(".staging-{}-{next}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(Error::io(path)(error)),
            }
        }
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn publish(mut self, to: &Path) -> Result<()> {
        rename_new(&self.0, to).map_err(Error::io(to))?;
        self.0.clear();
        Ok(())
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        if !self.0.as_os_str().is_empty() {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
}

#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
pub(crate) fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
    use std::ffi::{CString, c_char, c_int, c_uint};
    use std::os::unix::ffi::OsStrExt;

    unsafe extern "C" {
        fn renameat2(
            old_fd: c_int,
            old: *const c_char,
            new_fd: c_int,
            new: *const c_char,
            flags: c_uint,
        ) -> c_int;
    }
    let from = CString::new(from.as_os_str().as_bytes())?;
    let to = CString::new(to.as_os_str().as_bytes())?;
    const AT_FDCWD: c_int = -100;
    const RENAME_NOREPLACE: c_uint = 1;
    // SAFETY: Both paths are live, nul-terminated strings. Relative paths use the current directory.
    if unsafe {
        renameat2(
            AT_FDCWD,
            from.as_ptr(),
            AT_FDCWD,
            to.as_ptr(),
            RENAME_NOREPLACE,
        )
    } == 0
    {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(windows)]
#[allow(unsafe_code)]
pub(crate) fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileW(from: *const u16, to: *const u16) -> i32;
    }
    let wide = |path: &Path| {
        let path: Vec<u16> = path.as_os_str().encode_wide().collect();
        if path.contains(&0) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "a file name contains a nul",
            ));
        }
        Ok(path.into_iter().chain([0]).collect::<Vec<_>>())
    };
    let from = wide(from)?;
    let to = wide(to)?;
    // SAFETY: Both paths are live, nul-terminated UTF-16 strings.
    if unsafe { MoveFileW(from.as_ptr(), to.as_ptr()) } != 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
pub(crate) fn rename_new(_from: &Path, _to: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}
