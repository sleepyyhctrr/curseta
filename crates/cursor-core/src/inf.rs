//! The `install.inf` that Windows packs carry. It is only read: nothing in it is ever run.

use std::collections::BTreeMap;

use crate::import::ImportBudget;
use crate::{Error, Result, Role};

/// What an `.inf` says about its pointers: the name of the scheme and the file of each role, without folders.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Scheme {
    pub name: Option<String>,
    pub files: BTreeMap<Role, String>,
}

/// UTF-16, UTF-8 or the Western page, which are the ones that packs use.
fn text(data: &[u8]) -> String {
    match data {
        [0xFF, 0xFE, rest @ ..] => String::from_utf16_lossy(
            &rest
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_le_bytes(*c))
                .collect::<Vec<_>>(),
        ),
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        _ => std::str::from_utf8(data).map_or_else(
            |_| data.iter().map(|b| char::from(*b)).collect(),
            str::to_owned,
        ),
    }
}

/// Splits by commas that are not inside of quotes, and takes the quotes away.
fn fields(line: &str) -> Result<Vec<String>> {
    let (mut out, mut quoted) = (vec![String::new()], false);
    for c in line.chars() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => {
                if out.len() == 128 {
                    return Err(Error::TooLarge("the INF field count"));
                }
                out.push(String::new());
            }
            _ => {
                if let Some(last) = out.last_mut() {
                    last.push(c)
                }
            }
        }
    }
    Ok(out.iter().map(|f| f.trim().to_owned()).collect())
}

pub fn read(data: &[u8]) -> Scheme {
    read_with(data, &mut ImportBudget::default()).unwrap_or_default()
}

pub(crate) fn read_with(data: &[u8], budget: &mut ImportBudget) -> Result<Scheme> {
    budget.inf(data.len())?;
    let text = text(data);
    let mut strings = BTreeMap::new();
    let lines = || {
        text.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with(';'))
    };
    let mut in_strings = false;
    for line in lines() {
        if line.starts_with('[') {
            in_strings = line.eq_ignore_ascii_case("[strings]");
        } else if in_strings && let Some((key, value)) = line.split_once('=') {
            strings.insert(
                key.trim().to_lowercase(),
                value.trim().trim_matches('"').to_owned(),
            );
        }
    }
    // Expand only one level. Charge before copying a string that may be repeated many times.
    let mut expand = |value: &str| -> Result<String> {
        let mut out = String::new();
        for (i, part) in value.split('%').enumerate() {
            let piece = if i % 2 == 1 {
                strings
                    .get(&part.to_lowercase())
                    .map_or(part, String::as_str)
            } else {
                part
            };
            budget.inf(piece.len())?;
            out.push_str(piece);
        }
        Ok(out)
    };
    let file = |path: &str| {
        let name = path
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or_default()
            .trim()
            .trim_matches('"')
            .to_owned();
        (!name.is_empty()).then_some(name)
    };

    let mut scheme = Scheme::default();
    let mut in_strings = false;
    for line in lines() {
        if line.starts_with('[') {
            in_strings = line.eq_ignore_ascii_case("[strings]");
            continue;
        }
        if in_strings {
            continue;
        }
        let parts = fields(line)?;
        let [root, key, value, _, rest @ ..] = parts.as_slice() else {
            continue;
        };
        if !root.eq_ignore_ascii_case("HKCU") && !root.eq_ignore_ascii_case("HKLM") {
            continue;
        }
        let key = expand(key)?.to_lowercase();
        if key.ends_with(r"control panel\cursors\schemes") {
            scheme.name = Some(expand(value)?).filter(|n| !n.is_empty());
            // One list for all, in the order of the roles, and written with or without quotes.
            let list = expand(&rest.join(","))?;
            for (role, path) in Role::ALL.into_iter().zip(list.split(',')) {
                if let Some(name) = file(path) {
                    scheme.files.entry(role).or_insert(name);
                }
            }
        } else if key.ends_with(r"control panel\cursors") {
            if value.is_empty() {
                if scheme.name.is_none()
                    && let Some(name) = rest.first()
                {
                    scheme.name = Some(expand(name)?).filter(|n| !n.is_empty());
                }
            } else if let Some((role, path)) = Role::from_name(value).zip(rest.first())
                && let Some(name) = file(&expand(path)?)
            {
                scheme.files.insert(role, name);
            }
        }
    }
    Ok(scheme)
}
