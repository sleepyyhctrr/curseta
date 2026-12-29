//! Packs that many people know. Curseta does not carry them: it says whose they are, under which licence and where to get them.
//!
//! The licences were read in each repository. See `docs/PACKS.md`.

use serde::Deserialize;

use crate::Result;

/// What a pack looks like, to find one by taste.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    /// Plain shapes with few details.
    Minimal,
    /// The arrow of always.
    Classic,
    /// Many colours to choose, or a palette of its own.
    Colourful,
    Pixel,
    /// Hands, characters and other surprises.
    Playful,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Known {
    pub name: String,
    pub author: String,
    /// An SPDX name, or nothing when it could not be checked.
    pub license: Option<String>,
    pub page: String,
    /// How the names of its variants begin.
    pub begins: Vec<String>,
    /// Something that the user should know before getting it.
    pub note: Option<String>,
    /// Whether its author gives it ready for Windows. The others come as Linux themes, which Curseta also opens.
    pub windows: bool,
    pub style: Style,
}

pub fn all() -> Result<Vec<Known>> {
    Ok(serde_json::from_str(include_str!("catalogue.json"))?)
}

/// The known pack that a name seems to belong to. It is a clue, and it has to be shown as such: anybody can use a name.
pub fn by_name(name: &str) -> Option<Known> {
    let name = name.to_lowercase();
    all()
        .ok()?
        .into_iter()
        .find(|k| k.begins.iter().any(|b| name.starts_with(&b.to_lowercase())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_says_whose_it_is_and_where() {
        let known = all().unwrap();
        assert!(known.len() >= 8);
        for k in &known {
            assert!(
                k.page.starts_with("https://") && !k.author.is_empty() && !k.begins.is_empty(),
                "{}",
                k.name
            );
            assert_eq!(
                by_name(&k.begins[0]).as_ref(),
                Some(k),
                "two packs that begin in the same way"
            );
            assert!(
                k.license.is_some() || k.note.is_some(),
                "{} does not say why its licence is not known",
                k.name
            );
        }
        assert_eq!(
            by_name("Bibata-Modern-Ice-Right-Large Cursors")
                .unwrap()
                .license
                .as_deref(),
            Some("GPL-3.0")
        );
        assert_eq!(by_name("My own"), None);
    }
}
