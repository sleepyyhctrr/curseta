//! A pack as a theme of Linux: a folder with `index.theme` and `cursors/`, which every desktop knows how to read.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::library::Installed;
use crate::{Error, PackInfo, Result, Role, xcursor};

/// The names under which desktops ask for a role. The first is the file and the others are links to it.
/// They are those of CSS, of the old font of X, of Qt and GTK, and the hashes that old programs make from the drawing,
/// as the themes Breeze and DMZ link them. Windows has no drawing for the rest, so they are inherited.
#[rustfmt::skip]
pub fn names(role: Role) -> &'static [&'static str] {
    match role {
        Role::Arrow => &["default", "left_ptr", "arrow", "top_left_arrow"],
        Role::Help => &["help", "question_arrow", "left_ptr_help", "whats_this",
            "d9ce0ab605698f320427677b458ad60b", "5c6cd98b3f3ebcb1f9c7f1c204630408"],
        Role::AppStarting => &["progress", "left_ptr_watch", "half-busy", "00000000000000020006000e7e9ffc3f",
            "08e8e1c95fe2fc01f976f1e063a24ccd", "3ecb610c1bf2410f44200f48c40d3599"],
        Role::Wait => &["wait", "watch"],
        Role::Crosshair => &["crosshair", "cross", "tcross"],
        Role::IBeam => &["text", "xterm", "ibeam"],
        Role::NWPen => &["pencil", "draft"],
        Role::No => &["not-allowed", "crossed_circle", "forbidden", "no-drop", "dnd-no-drop", "circle",
            "03b6e0fcb3499374a867c041f52298f0"],
        Role::SizeNS => &["ns-resize", "sb_v_double_arrow", "size_ver", "v_double_arrow", "double_arrow",
            "row-resize", "split_v", "n-resize", "s-resize", "top_side", "bottom_side",
            "00008160000006810000408080010102", "2870a09082c103050810ffdffffe0204"],
        Role::SizeWE => &["ew-resize", "sb_h_double_arrow", "size_hor", "h_double_arrow", "col-resize",
            "split_h", "e-resize", "w-resize", "left_side", "right_side",
            "028006030e0e7ebffc7f7070c0600140", "14fef782d02440884392942c11205230"],
        Role::SizeNWSE => &["nwse-resize", "size_fdiag", "bd_double_arrow", "nw-resize", "se-resize",
            "top_left_corner", "bottom_right_corner", "c7088f0f3e6c8088236ef8e1e3e70000"],
        Role::SizeNESW => &["nesw-resize", "size_bdiag", "fd_double_arrow", "ne-resize", "sw-resize",
            "top_right_corner", "bottom_left_corner", "fcf1c3c7cd4491d801f1e1c78f100000"],
        Role::SizeAll => &["all-scroll", "fleur", "size_all", "move"],
        Role::UpArrow => &["up-arrow", "sb_up_arrow", "center_ptr"],
        Role::Hand => &["pointer", "hand2", "hand1", "hand", "pointing_hand",
            "9d800788f1b08800ae810202380a0822", "e29285e634086352946a0e7090d73106"],
        // Linux has no name for these two.
        Role::Pin | Role::Person => &[],
    }
}

/// Everything that goes inside of the folder of a theme, before it is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Theme {
    /// By their path inside of the folder, with `/`.
    pub files: BTreeMap<String, Vec<u8>>,
    /// Other names in `cursors/` and the file of `cursors/` that each one means.
    pub links: BTreeMap<String, String>,
}

impl Theme {
    /// `inherits` is a theme that exists, for the pointers that the pack does not bring.
    pub fn of(pack: &Installed, inherits: Option<&str>) -> Result<Self> {
        let mut files = BTreeMap::new();
        let mut links = BTreeMap::new();
        for (role, pointer) in pack.pointers()? {
            let Some((own, others)) = names(role).split_first() else {
                continue;
            };
            files.insert(format!("cursors/{own}"), xcursor::write(&pointer)?);
            links.extend(others.iter().map(|n| ((*n).to_owned(), (*own).to_owned())));
        }
        if files.is_empty() {
            return Err(Error::Pack("there is no pointer that Linux has".into()));
        }
        files.insert(
            "index.theme".to_owned(),
            index(&pack.info, pack.files.keys().copied(), inherits).into_bytes(),
        );
        // The licence goes with the drawings wherever they are copied.
        let license = pack.folder.join("LICENSE.txt");
        match crate::files::read_limited(&license, crate::limits::FILE as u64) {
            Ok(text) => {
                files.insert("LICENSE.txt".to_owned(), text);
            }
            Err(Error::Io { source, .. }) if source.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        Ok(Self { files, links })
    }

    /// Makes the folder. Whatever already has that name is left as it is, and a failure leaves nothing.
    pub fn write_new(&self, folder: &Path) -> Result<()> {
        if let Some(parent) = folder.parent() {
            std::fs::create_dir_all(parent).map_err(Error::io(parent))?;
        }
        std::fs::create_dir(folder).map_err(Error::io(folder))?;
        self.fill(folder).inspect_err(|_| {
            // It was made here a moment ago, so there is nothing of anybody else inside.
            let _ = std::fs::remove_dir_all(folder);
        })
    }

    pub fn write_staged(&self, staging: &crate::Staging) -> Result<()> {
        self.fill(staging.path())
    }

    fn fill(&self, folder: &Path) -> Result<()> {
        let cursors = folder.join("cursors");
        std::fs::create_dir(&cursors).map_err(Error::io(&cursors))?;
        for (name, body) in &self.files {
            let path = folder.join(name);
            std::fs::write(&path, body).map_err(Error::io(&path))?;
        }
        for (name, target) in &self.links {
            let path = cursors.join(name);
            #[cfg(unix)]
            std::os::unix::fs::symlink(target, &path).map_err(Error::io(&path))?;
            // Windows asks for permissions to link, and a copy reads the same.
            #[cfg(not(unix))]
            std::fs::copy(cursors.join(target), &path)
                .map(drop)
                .map_err(Error::io(&path))?;
        }
        Ok(())
    }
}

/// A value of `index.theme` is one line.
fn line(text: &str) -> String {
    let plain: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    plain.trim().to_owned()
}

fn index(info: &PackInfo, roles: impl Iterator<Item = Role>, inherits: Option<&str>) -> String {
    // Unknown is left out, never guessed. A mixture names every pack that it took from.
    let credits: BTreeSet<String> = roles
        .map(|role| {
            let credit = info.credit(role);
            let mut words = Vec::new();
            if !info.mixed.is_empty() {
                words.push(format!("From: {}.", line(&credit.pack)));
            }
            if let Some(author) = &credit.author {
                words.push(format!("Author: {}.", line(author)));
            }
            if let Some(license) = &credit.license {
                words.push(format!("License: {}.", line(license)));
            }
            words.join(" ")
        })
        .filter(|c| !c.is_empty())
        .collect();
    let mut out = format!("[Icon Theme]\nName={}\n", line(&info.name));
    if !credits.is_empty() {
        let credits: Vec<_> = credits.into_iter().collect();
        out += &format!("Comment={}\n", credits.join(" "));
    }
    if let Some(parent) = inherits {
        out += &format!("Inherits={parent}\n");
    }
    out
}
