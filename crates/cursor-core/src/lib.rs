//! The part of Punterola without windows: it reads, writes, describes and applies pointer packs.
//!
//! Nothing here draws an interface or talks to a real desktop. A desktop is a [`system::PointerSystem`].
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

pub mod ani;
pub mod archive;
pub mod catalogue;
pub mod collection;
pub mod concept;
pub mod cur;
mod error;
mod files;
#[doc(hidden)]
pub use files::{Staging, read_limited};
pub mod history;
mod image;
mod import;
pub mod inf;
pub mod library;
pub mod linux_theme;
pub mod pack;
pub mod role;
pub mod system;
mod together;
pub mod xcursor;

pub use error::{Error, Result};
pub use image::{Frame, Image, Pointer, Step};
pub use pack::{Credit, Pack, PackInfo};
pub use role::Role;
pub use together::together;

/// What a file or a pack may hold. A pack comes from strangers.
pub mod limits {
    pub const FILE: usize = 16 * 1024 * 1024;
    pub const SIDE: u32 = 256;
    pub const IMAGES: usize = 32;
    pub const FRAMES: usize = 256;
    pub const STEPS: usize = 1024;
    pub const PIXEL_BYTES: u64 = 64 * 1024 * 1024;
    pub const PACK_FILES: usize = 4096;
    pub const PACK_BYTES: u64 = 256 * 1024 * 1024;
}

/// Reads a pointer whatever its format is: `.cur`, `.ani` or `XCursor`.
pub fn read(data: &[u8]) -> Result<Pointer> {
    read_with(data, &mut image::Budget::default())
}

pub(crate) fn read_with(data: &[u8], budget: &mut image::Budget) -> Result<Pointer> {
    if data.starts_with(b"RIFF") {
        ani::read_with(data, budget)
    } else if data.starts_with(b"Xcur") {
        xcursor::read_with(data, budget)
    } else {
        cur::read_with(data, budget)
    }
}

/// Its first frame, still, after checking the whole file as [`read`] does.
pub fn read_first(data: &[u8]) -> Result<Pointer> {
    if data.starts_with(b"RIFF") {
        ani::read_first(data)
    } else {
        read(data).map(Pointer::into_first)
    }
}

/// Writes the form that Windows reads: `.cur` when it is still and `.ani` when it moves.
pub fn write(pointer: &Pointer) -> Result<Vec<u8>> {
    if pointer.is_animated() {
        ani::write(pointer)
    } else {
        cur::write(pointer)
    }
}
