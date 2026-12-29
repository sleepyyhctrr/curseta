use serde::{Deserialize, Serialize};

/// The 17 pointers of Windows, in the order in which a scheme keeps them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Role {
    Arrow,
    Help,
    AppStarting,
    Wait,
    Crosshair,
    IBeam,
    NWPen,
    No,
    SizeNS,
    SizeWE,
    SizeNWSE,
    SizeNESW,
    SizeAll,
    UpArrow,
    Hand,
    Pin,
    Person,
}

impl Role {
    pub const ALL: [Self; 17] = [
        Self::Arrow,
        Self::Help,
        Self::AppStarting,
        Self::Wait,
        Self::Crosshair,
        Self::IBeam,
        Self::NWPen,
        Self::No,
        Self::SizeNS,
        Self::SizeWE,
        Self::SizeNWSE,
        Self::SizeNESW,
        Self::SizeAll,
        Self::UpArrow,
        Self::Hand,
        Self::Pin,
        Self::Person,
    ];

    /// The value of `HKCU\Control Panel\Cursors`.
    pub fn name(self) -> &'static str {
        self.aliases().0
    }

    /// The file of the standard scheme of Windows 10 and 11. Two of them are drawn by Windows without a file.
    pub fn windows_file(self) -> Option<&'static str> {
        Some(match self {
            Self::Arrow => "aero_arrow.cur",
            Self::Help => "aero_helpsel.cur",
            Self::AppStarting => "aero_working.ani",
            Self::Wait => "aero_busy.ani",
            Self::Crosshair | Self::IBeam => return None,
            Self::NWPen => "aero_pen.cur",
            Self::No => "aero_unavail.cur",
            Self::SizeNS => "aero_ns.cur",
            Self::SizeWE => "aero_ew.cur",
            Self::SizeNWSE => "aero_nwse.cur",
            Self::SizeNESW => "aero_nesw.cur",
            Self::SizeAll => "aero_move.cur",
            Self::UpArrow => "aero_up.cur",
            Self::Hand => "aero_link.cur",
            Self::Pin => "aero_pin.cur",
            Self::Person => "aero_person.cur",
        })
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|r| r.name().eq_ignore_ascii_case(name))
    }

    /// The role of a file that nobody describes, by how packs usually call it, and how good the name is: less is better.
    /// In a Linux theme `pointer` is the hand, and in a Windows pack it is the arrow.
    pub fn guess(stem: &str, linux: bool) -> Option<(Self, usize)> {
        let plain = |name: &str| {
            name.chars()
                .filter(|c| c.is_alphanumeric())
                .flat_map(char::to_lowercase)
                .collect::<String>()
        };
        let wanted = plain(stem);
        Self::ALL.into_iter().find_map(|role| {
            let (own, theme, files) = role.aliases();
            let names: Vec<&str> = if linux {
                theme.to_vec()
            } else {
                [&[own], files, theme].concat()
            };
            names.iter().enumerate().find_map(|(pos, n)| {
                if n.eq_ignore_ascii_case(stem) {
                    Some((role, pos * 2))
                } else if plain(n) == wanted {
                    Some((role, pos * 2 + 1))
                } else {
                    None
                }
            })
        })
    }

    /// Its value in Windows, its names in Linux themes and other names seen in packs.
    fn aliases(
        self,
    ) -> (
        &'static str,
        &'static [&'static str],
        &'static [&'static str],
    ) {
        match self {
            Self::Arrow => (
                "Arrow",
                &["default", "left_ptr"],
                &["pointer", "normal", "normal select", "aero_arrow"],
            ),
            Self::Help => (
                "Help",
                &["help", "question_arrow", "left_ptr_help", "whats_this"],
                &["help select", "aero_helpsel"],
            ),
            Self::AppStarting => (
                "AppStarting",
                &["progress", "left_ptr_watch", "half-busy"],
                &[
                    "work",
                    "working",
                    "working in background",
                    "background",
                    "aero_working",
                ],
            ),
            Self::Wait => (
                "Wait",
                &["wait", "watch"],
                &["busy", "loading", "aero_busy"],
            ),
            Self::Crosshair => (
                "Crosshair",
                &["crosshair", "cross", "tcross"],
                &["precision", "precision select", "aero_cross"],
            ),
            Self::IBeam => (
                "IBeam",
                &["text", "xterm"],
                &["beam", "text select", "aero_text"],
            ),
            Self::NWPen => ("NWPen", &["pencil"], &["handwriting", "pen", "aero_pen"]),
            Self::No => (
                "No",
                &["not-allowed", "crossed_circle", "forbidden", "no-drop"],
                &["unavailable", "unavailiable", "aero_unavail"],
            ),
            Self::SizeNS => (
                "SizeNS",
                &["ns-resize", "sb_v_double_arrow", "size_ver", "row-resize"],
                &["vert", "vertical", "vertical resize", "aero_ns"],
            ),
            Self::SizeWE => (
                "SizeWE",
                &["ew-resize", "sb_h_double_arrow", "size_hor", "col-resize"],
                &["horz", "horizontal", "horizontal resize", "aero_ew"],
            ),
            Self::SizeNWSE => (
                "SizeNWSE",
                &["nwse-resize", "size_fdiag", "bd_double_arrow"],
                &["dgn1", "diagonal1", "diagonal resize 1", "aero_nwse"],
            ),
            Self::SizeNESW => (
                "SizeNESW",
                &["nesw-resize", "size_bdiag", "fd_double_arrow"],
                &["dgn2", "diagonal2", "diagonal resize 2", "aero_nesw"],
            ),
            Self::SizeAll => (
                "SizeAll",
                &["all-scroll", "fleur", "size_all", "move"],
                &["aero_move"],
            ),
            Self::UpArrow => (
                "UpArrow",
                &["up-arrow", "sb_up_arrow", "center_ptr"],
                &["alternate", "alternate select", "aero_up"],
            ),
            Self::Hand => (
                "Hand",
                &["pointer", "hand2", "hand1", "pointing_hand"],
                &["link", "link select", "aero_link"],
            ),
            Self::Pin => ("Pin", &[], &["location", "location select", "aero_pin"]),
            Self::Person => ("Person", &[], &["person select", "aero_person"]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_alias_beats_punctuation_stripped_match() {
        let exact = Role::guess("size_fdiag", true).unwrap();
        let loose = Role::guess("size-fdiag", true).unwrap();
        assert_eq!(exact.0, Role::SizeNWSE);
        assert_eq!(loose.0, Role::SizeNWSE);
        assert!(exact.1 < loose.1);
    }
}
