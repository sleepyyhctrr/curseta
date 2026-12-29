//! Packs that many people know. Punterola does not carry them: it says whose they are, under which licence and where to get them.
//!
//! The licences were read in each repository. See `docs/PACKS.md`.

use serde::Deserialize;

use crate::Result;

/// What a pack looks like, to find one by taste.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, Deserialize)]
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
    pub note: Option<Note>,
    /// Whether its author gives it ready for Windows. The others come as Linux themes, which Punterola also opens.
    pub windows: bool,
    pub style: Style,
}

/// A short catalogue note in both languages of the window.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Note {
    pub es: String,
    pub en: String,
}

pub fn all() -> Result<Vec<Known>> {
    Ok(serde_json::from_str(include_str!("catalogue.json"))?)
}

/// The known pack that a name seems to belong to. It is a clue, and it has to be shown as such: anybody can use a name.
pub fn by_name(name: &str) -> Option<Known> {
    let name = name.to_lowercase();
    // The longest beginning wins: `BreezeX` also begins as `Breeze` does.
    all()
        .ok()?
        .into_iter()
        .filter_map(|k| {
            let length = k
                .begins
                .iter()
                .filter(|b| name.starts_with(&b.to_lowercase()))
                .map(String::len)
                .max()?;
            Some((length, k))
        })
        .max_by_key(|(length, _)| *length)
        .map(|(_, k)| k)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_says_whose_it_is_and_where() {
        let known = all().unwrap();
        assert!(known.len() >= 30);
        for k in &known {
            assert!(
                k.page.starts_with("https://") && !k.author.is_empty() && !k.begins.is_empty(),
                "{}",
                k.name
            );
            for begin in &k.begins {
                assert_eq!(
                    by_name(begin).as_ref(),
                    Some(k),
                    "two packs that begin in the same way: {begin}"
                );
            }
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
        assert_eq!(by_name("BreezeX-Dark").unwrap().name, "BreezeX");
        assert_eq!(by_name("Breeze_Light").unwrap().name, "Breeze");
        assert_eq!(
            by_name("BreezeX-RoséPine Cursors").unwrap().name,
            "Rosé Pine"
        );
        assert_eq!(by_name("My own"), None);
    }
}
