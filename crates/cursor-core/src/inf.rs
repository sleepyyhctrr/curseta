//! The `install.inf` that Windows packs carry. It is only read: nothing in it is ever run.

use std::collections::BTreeMap;

use crate::Role;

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
fn fields(line: &str) -> Vec<String> {
    let (mut out, mut quoted) = (vec![String::new()], false);
    for c in line.chars() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(String::new()),
            _ => {
                if let Some(last) = out.last_mut() {
                    last.push(c)
                }
            }
        }
    }
    out.iter().map(|f| f.trim().to_owned()).collect()
}

pub fn read(data: &[u8]) -> Scheme {
    let text = text(data);
    let mut strings = BTreeMap::new();
    let mut lines = Vec::new();
    let mut in_strings = false;
    for line in text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with(';'))
    {
        if line.starts_with('[') {
            in_strings = line.eq_ignore_ascii_case("[strings]");
        } else if in_strings {
            if let Some((key, value)) = line.split_once('=') {
                strings.insert(
                    key.trim().to_lowercase(),
                    value.trim().trim_matches('"').to_owned(),
                );
            }
        } else {
            lines.push(line);
        }
    }
    // %name% is a string of the file. The numbers, such as %10%, are folders of Windows and stay.
    let expand = |value: &str| {
        let mut parts = value.split('%');
        let mut out = parts.next().unwrap_or_default().to_owned();
        for (i, part) in parts.enumerate() {
            match strings.get(&part.to_lowercase()).filter(|_| i % 2 == 0) {
                Some(known) => out.push_str(known),
                None => out.push_str(part),
            }
        }
        out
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
    for line in lines {
        let parts = fields(line);
        let [root, key, value, _, rest @ ..] = parts.as_slice() else {
            continue;
        };
        if !root.eq_ignore_ascii_case("HKCU") && !root.eq_ignore_ascii_case("HKLM") {
            continue;
        }
        let key = expand(key).to_lowercase();
        if key.ends_with(r"control panel\cursors\schemes") {
            scheme.name = Some(expand(value)).filter(|n| !n.is_empty());
            // One list for all, in the order of the roles, and written with or without quotes.
            let list = expand(&rest.join(","));
            for (role, path) in Role::ALL.into_iter().zip(list.split(',')) {
                if let Some(name) = file(path) {
                    scheme.files.entry(role).or_insert(name);
                }
            }
        } else if key.ends_with(r"control panel\cursors") {
            if value.is_empty() {
                scheme.name = scheme
                    .name
                    .take()
                    .or_else(|| rest.first().map(|n| expand(n)).filter(|n| !n.is_empty()));
            } else if let Some((role, name)) =
                Role::from_name(value).zip(rest.first().and_then(|p| file(&expand(p))))
            {
                scheme.files.insert(role, name);
            }
        }
    }
    scheme
}
