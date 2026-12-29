use cursor_core::{Error, Role};

include!(concat!(env!("OUT_DIR"), "/i18n.rs"));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plural {
    One,
    Few,
    Many,
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Lang {
    Es,
    #[default]
    En,
    De,
    Fr,
    It,
    #[serde(rename = "pt-BR")]
    PtBr,
    Pl,
    Tr,
    Ja,
    Ko,
    #[serde(rename = "zh-Hans")]
    ZhHans,
    #[serde(rename = "zh-Hant")]
    ZhHant,
    Ru,
}

impl Lang {
    pub const ALL: [Self; 13] = [
        Self::Es,
        Self::En,
        Self::De,
        Self::Fr,
        Self::It,
        Self::PtBr,
        Self::Pl,
        Self::Tr,
        Self::Ja,
        Self::Ko,
        Self::ZhHans,
        Self::ZhHant,
        Self::Ru,
    ];

    pub const fn code(self) -> &'static str {
        match self {
            Self::Es => "es",
            Self::En => "en",
            Self::De => "de",
            Self::Fr => "fr",
            Self::It => "it",
            Self::PtBr => "pt-BR",
            Self::Pl => "pl",
            Self::Tr => "tr",
            Self::Ja => "ja",
            Self::Ko => "ko",
            Self::ZhHans => "zh-Hans",
            Self::ZhHant => "zh-Hant",
            Self::Ru => "ru",
        }
    }

    pub const fn native_name(self) -> &'static str {
        match self {
            Self::Es => "Español",
            Self::En => "English",
            Self::De => "Deutsch",
            Self::Fr => "Français",
            Self::It => "Italiano",
            Self::PtBr => "Português (Brasil)",
            Self::Pl => "Polski",
            Self::Tr => "Türkçe",
            Self::Ja => "日本語",
            Self::Ko => "한국어",
            Self::ZhHans => "简体中文",
            Self::ZhHant => "繁體中文",
            Self::Ru => "Русский",
        }
    }

    /// Zero-allocation lookup by English text. Missing entries fall back to English.
    pub fn t<'a>(self, es: &'a str, en: &'a str) -> &'a str {
        match self {
            Self::Es => es,
            Self::En => en,
            other => lookup(other, en).unwrap_or(en),
        }
    }

    /// Lookup using a disambiguating key when two contexts share the same English wording.
    pub fn t_key<'a>(self, key: &str, es: &'a str, en: &'a str) -> &'a str {
        match self {
            Self::Es => es,
            Self::En => en,
            other => lookup(other, key).unwrap_or(en),
        }
    }

    /// Cardinal plural category for non-negative integers in each supported language.
    pub const fn plural(self, n: u64) -> Plural {
        match self {
            Self::Ru => {
                let mod10 = n % 10;
                let mod100 = n % 100;
                if mod10 == 1 && mod100 != 11 {
                    Plural::One
                } else if mod10 >= 2 && mod10 <= 4 && !(mod100 >= 12 && mod100 <= 14) {
                    Plural::Few
                } else {
                    Plural::Many
                }
            }
            Self::Pl => {
                let mod10 = n % 10;
                let mod100 = n % 100;
                if n == 1 {
                    Plural::One
                } else if mod10 >= 2 && mod10 <= 4 && !(mod100 >= 12 && mod100 <= 14) {
                    Plural::Few
                } else {
                    Plural::Many
                }
            }
            Self::Ja | Self::Ko | Self::ZhHans | Self::ZhHant | Self::Tr => Plural::Many,
            Self::Es | Self::En | Self::De | Self::Fr | Self::It | Self::PtBr => {
                if n == 1 {
                    Plural::One
                } else {
                    Plural::Many
                }
            }
        }
    }

    /// Formats a pluralized template containing `{n}`.
    pub fn plural_n(
        self,
        n: u64,
        one: (&'static str, &'static str),
        other: (&'static str, &'static str),
        few_key: &'static str,
        many_key: &'static str,
    ) -> String {
        let template = match self {
            Self::Es => {
                if n == 1 {
                    one.0
                } else {
                    other.0
                }
            }
            Self::En => {
                if n == 1 {
                    one.1
                } else {
                    other.1
                }
            }
            lang => match lang.plural(n) {
                Plural::One => lookup(lang, one.1).unwrap_or(one.1),
                Plural::Few => lookup(lang, few_key)
                    .or_else(|| lookup(lang, other.1))
                    .unwrap_or(other.1),
                Plural::Many => lookup(lang, many_key)
                    .or_else(|| lookup(lang, other.1))
                    .unwrap_or(other.1),
            },
        };
        template.replace("{n}", &n.to_string())
    }

    pub fn role(self, role: Role) -> &'static str {
        let (es, en) = match role {
            Role::Arrow => ("Flecha", "Arrow"),
            Role::Help => ("Ayuda", "Help"),
            Role::AppStarting => ("En segundo plano", "Working"),
            Role::Wait => ("Espera", "Busy"),
            Role::Crosshair => ("Precisión", "Precision"),
            Role::IBeam => ("Texto", "Text"),
            Role::NWPen => ("Lápiz", "Pen"),
            Role::No => ("No disponible", "Unavailable"),
            Role::SizeNS => ("Vertical", "Vertical"),
            Role::SizeWE => ("Horizontal", "Horizontal"),
            Role::SizeNWSE => ("Diagonal 1", "Diagonal 1"),
            Role::SizeNESW => ("Diagonal 2", "Diagonal 2"),
            Role::SizeAll => ("Mover", "Move"),
            Role::UpArrow => ("Alternativa", "Alternate"),
            Role::Hand => ("Enlace", "Link"),
            Role::Pin => ("Ubicación", "Location"),
            Role::Person => ("Persona", "Person"),
        };
        self.t(es, en)
    }

    pub fn roles<'a>(self, names: impl IntoIterator<Item = &'a String>) -> String {
        names
            .into_iter()
            .map(|name| {
                if name.is_empty() {
                    self.t("Esquema", "Scheme").to_owned()
                } else {
                    Role::from_name(name)
                        .map_or_else(|| name.clone(), |role| self.role(role).to_owned())
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// What happened, for somebody who does not know what a RIFF is.
    pub fn error(self, error: &Error) -> String {
        match error {
            Error::Conflict => self.t(
                "Otro programa ha cambiado los cursores desde entonces. No se ha tocado nada.",
                "Another program changed the pointers since then. Nothing was touched."),
            Error::RestoreConflict(roles) => return self.t(
                "Revisa estos cambios externos en Historial: {roles}",
                "Review these external changes in History: {roles}",
            ).replace("{roles}", &self.roles(roles)),
            Error::PartlyRestored(roles) => return self.t(
                "Restauración parcial. Se conservaron los cambios en: {roles}",
                "Partial restoration. Changes were kept in: {roles}",
            ).replace("{roles}", &self.roles(roles)),
            Error::HistoryBlocked(_) => self.t(
                "No se puede leer un registro del Historial y quizá quedó un cambio a medias. Míralo en Historial.",
                "A record of the History cannot be read, and a change may be unfinished. Look at it in History."),
            Error::MissingResource(path) => return self.t(
                "Falta este recurso de cursor: {path}",
                "This cursor resource is missing: {path}",
            ).replace("{path}", &path.display().to_string()),
            Error::PackInUse => self.t("Este pack está en uso.", "This pack is in use."),
            Error::Pack(_) => self.t(
                "No he encontrado cursores ahí. Prueba con el .zip o .tar que se descarga, o con su carpeta.",
                "There are no pointers in there. Try the .zip or .tar that you downloaded, or its folder."),
            Error::TooLarge(_) => self.t("Es demasiado grande para ser un pack de cursores.", "It is too large to be a pointer pack."),
            Error::System(_) => self.t(
                "El sistema no ha podido completar el cambio. Revisa el Historial.",
                "The system could not complete the change. Check History."),
            Error::Broken { .. } => self.t(
                "El cambio se interrumpió. Revisa la restauración en Historial.",
                "The change was interrupted. Review the restoration in History."),
            Error::Io { path, .. } => return self.t(
                "No se ha podido leer o guardar: {path}",
                "It could not be read or saved: {path}",
            ).replace("{path}", &path.display().to_string()),
            other => return other.to_string(),
        }.to_owned()
    }
}

impl Lang {
    /// Maps a POSIX or BCP-47 locale tag (such as `zh-Hans-CN`, `zh_TW.UTF-8`, or `pt_BR`) to a supported language.
    pub fn from_locale(raw: &str) -> Option<Self> {
        let base = raw.trim().split(['.', '@']).next()?.replace('_', "-");
        let lower = base.to_ascii_lowercase();
        let mut parts = lower.split('-');
        let primary = parts.next()?;
        match primary {
            "es" => Some(Self::Es),
            "en" => Some(Self::En),
            "de" => Some(Self::De),
            "fr" => Some(Self::Fr),
            "it" => Some(Self::It),
            "pt" => Some(Self::PtBr),
            "pl" => Some(Self::Pl),
            "tr" => Some(Self::Tr),
            "ja" => Some(Self::Ja),
            "ko" => Some(Self::Ko),
            "ru" => Some(Self::Ru),
            "zh" => {
                let rest: Vec<&str> = parts.collect();
                if rest
                    .iter()
                    .any(|p| matches!(*p, "hant" | "tw" | "hk" | "mo" | "cht"))
                {
                    Some(Self::ZhHant)
                } else {
                    Some(Self::ZhHans)
                }
            }
            _ => None,
        }
    }

    /// Detects the system language among the 13 included ones, falling back to English.
    pub fn of_the_system() -> Self {
        let env = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .find_map(|v| std::env::var(v).ok().filter(|l| !l.is_empty()));
        if let Some(locale) = env {
            return Self::from_locale(&locale).unwrap_or(Self::En);
        }
        #[cfg(windows)]
        if let Some(locale) = windows_locale() {
            return Self::from_locale(&locale).unwrap_or(Self::En);
        }
        Self::En
    }
}

#[cfg(windows)]
fn windows_locale() -> Option<String> {
    windows_registry::CURRENT_USER
        .open(r"Control Panel\International")
        .ok()?
        .get_string("LocaleName")
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::Path;

    #[test]
    fn locale_detection_handles_chinese_scripts_and_regional_tags() {
        assert_eq!(Lang::from_locale("es_ES.UTF-8"), Some(Lang::Es));
        assert_eq!(Lang::from_locale("en-GB"), Some(Lang::En));
        assert_eq!(Lang::from_locale("de_DE.UTF-8@euro"), Some(Lang::De));
        assert_eq!(Lang::from_locale("fr_FR"), Some(Lang::Fr));
        assert_eq!(Lang::from_locale("it-IT"), Some(Lang::It));
        assert_eq!(Lang::from_locale("pt_BR.UTF-8"), Some(Lang::PtBr));
        assert_eq!(Lang::from_locale("pt-BR"), Some(Lang::PtBr));
        assert_eq!(Lang::from_locale("pl_PL"), Some(Lang::Pl));
        assert_eq!(Lang::from_locale("tr-TR"), Some(Lang::Tr));
        assert_eq!(Lang::from_locale("ja_JP.UTF-8"), Some(Lang::Ja));
        assert_eq!(Lang::from_locale("ko-KR"), Some(Lang::Ko));
        assert_eq!(Lang::from_locale("ru_RU.UTF-8"), Some(Lang::Ru));
        assert_eq!(Lang::from_locale("zh-Hans"), Some(Lang::ZhHans));
        assert_eq!(Lang::from_locale("zh-Hans-CN"), Some(Lang::ZhHans));
        assert_eq!(Lang::from_locale("zh_CN.UTF-8"), Some(Lang::ZhHans));
        assert_eq!(Lang::from_locale("zh_SG"), Some(Lang::ZhHans));
        assert_eq!(Lang::from_locale("zh"), Some(Lang::ZhHans));
        assert_eq!(Lang::from_locale("zh-Hant"), Some(Lang::ZhHant));
        assert_eq!(Lang::from_locale("zh-Hant-TW"), Some(Lang::ZhHant));
        assert_eq!(Lang::from_locale("zh_TW.UTF-8"), Some(Lang::ZhHant));
        assert_eq!(Lang::from_locale("zh-HK"), Some(Lang::ZhHant));
        assert_eq!(Lang::from_locale("zh-MO"), Some(Lang::ZhHant));
        assert_eq!(Lang::from_locale("C"), None);
        assert_eq!(Lang::from_locale("POSIX"), None);
        assert_eq!(Lang::from_locale("nl-NL"), None);
    }

    #[test]
    fn plural_rules_match_russian_polish_cjk_turkish_and_romance() {
        assert_eq!(Lang::Ru.plural(1), Plural::One);
        assert_eq!(Lang::Ru.plural(21), Plural::One);
        assert_eq!(Lang::Ru.plural(2), Plural::Few);
        assert_eq!(Lang::Ru.plural(24), Plural::Few);
        assert_eq!(Lang::Ru.plural(5), Plural::Many);
        assert_eq!(Lang::Ru.plural(11), Plural::Many);
        assert_eq!(Lang::Ru.plural(14), Plural::Many);

        assert_eq!(Lang::Pl.plural(1), Plural::One);
        assert_eq!(Lang::Pl.plural(2), Plural::Few);
        assert_eq!(Lang::Pl.plural(4), Plural::Few);
        assert_eq!(Lang::Pl.plural(22), Plural::Few);
        assert_eq!(Lang::Pl.plural(5), Plural::Many);
        assert_eq!(Lang::Pl.plural(12), Plural::Many);
        assert_eq!(Lang::Pl.plural(21), Plural::Many);

        for lang in [Lang::Ja, Lang::Ko, Lang::ZhHans, Lang::ZhHant, Lang::Tr] {
            for n in [0, 1, 2, 5, 21] {
                assert_eq!(lang.plural(n), Plural::Many, "{lang:?} {n}");
            }
        }
        assert_eq!(Lang::Es.plural(1), Plural::One);
        assert_eq!(Lang::Es.plural(2), Plural::Many);
    }

    #[test]
    fn missing_key_falls_back_to_english() {
        assert_eq!(
            Lang::De.t("Texto que no existe", "Missing fallback text"),
            "Missing fallback text"
        );
        assert_eq!(
            Lang::Ja.t("Texto que no existe", "Missing fallback text"),
            "Missing fallback text"
        );
    }

    fn placeholders(text: &str) -> Vec<&str> {
        let mut found = Vec::new();
        let mut rest = text;
        while let Some(start) = rest.find('{') {
            let after = &rest[start..];
            let Some(end) = after.find('}') else {
                break;
            };
            found.push(&after[..=end]);
            rest = &after[end + 1..];
        }
        found.sort_unstable();
        found
    }

    fn load_file(code: &str) -> BTreeMap<String, String> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("i18n")
            .join(format!("{code}.txt"));
        let raw = std::fs::read_to_string(&path).unwrap_or_default();
        let text = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
        let mut map = BTreeMap::new();
        for line in text.lines() {
            if line.is_empty() {
                continue;
            }
            if let Some((k, v)) = line.split_once('\t') {
                map.insert(k.replace("\\n", "\n"), v.replace("\\n", "\n"));
            }
        }
        map
    }

    #[test]
    fn all_eleven_translation_files_match_keys_and_placeholders() {
        let base_langs: Vec<Lang> = Lang::ALL
            .into_iter()
            .filter(|l| !matches!(l, Lang::Es | Lang::En))
            .collect();
        assert_eq!(base_langs.len(), 11);

        let reference: BTreeSet<String> = load_file("de").keys().cloned().collect();
        assert!(reference.len() >= 200, "unexpectedly small reference table");

        for lang in base_langs {
            let map = load_file(lang.code());
            for key in &reference {
                assert!(
                    map.contains_key(key),
                    "missing key {key:?} in {}",
                    lang.code()
                );
            }
            for (key, value) in &map {
                let base_key = key
                    .strip_suffix(" [one]")
                    .or_else(|| key.strip_suffix(" [few]"))
                    .or_else(|| key.strip_suffix(" [many]"))
                    .or_else(|| key.strip_prefix("zone."))
                    .unwrap_or(key);
                assert_eq!(
                    placeholders(base_key),
                    placeholders(value),
                    "placeholder mismatch in {} for {key:?} -> {value:?}",
                    lang.code()
                );
                assert_eq!(
                    lookup(lang, key),
                    Some(value.as_str()),
                    "compiled table mismatch in {} for {key:?}",
                    lang.code()
                );
            }
        }
        // Russian and Polish must provide 3-form plural keys.
        for lang in [Lang::Ru, Lang::Pl] {
            let map = load_file(lang.code());
            for few in [
                "{n} packs added. [few]",
                "{n} pointers [few]",
                "{n} animated [few]",
                "The other {n} will be the system ones. [few]",
                "{n} minutes ago [few]",
                "{n} hours ago [few]",
                "{n} days ago [few]",
            ] {
                assert!(map.contains_key(few), "missing {few:?} in {}", lang.code());
            }
        }
    }

    #[test]
    fn every_source_string_exists_in_all_eleven_languages() {
        let mut required = BTreeSet::new();
        let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        collect_rs_files(&src_dir, &mut files);
        for path in files {
            let content = std::fs::read_to_string(&path).unwrap_or_default();
            let code = content.split("#[cfg(test)]").next().unwrap_or(&content);
            extract_calls(code, ".t(", 1, &mut required);
            extract_calls(code, ".t_key(", 0, &mut required);
            extract_role_tuples(code, &mut required);
        }
        if let Ok(known) = cursor_core::catalogue::all() {
            for item in known {
                if let Some(note) = item.note {
                    required.insert(note.en);
                }
            }
        }
        assert!(required.len() >= 190, "extracted only {}", required.len());

        for lang in Lang::ALL {
            if matches!(lang, Lang::Es | Lang::En) {
                continue;
            }
            for key in &required {
                assert!(
                    lookup(lang, key).is_some(),
                    "missing translation in {} for {key:?}",
                    lang.code()
                );
            }
        }
    }

    fn collect_rs_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_rs_files(&path, out);
            } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
                out.push(path);
            }
        }
    }

    fn parse_rust_str(bytes: &[u8], start: usize) -> Option<(String, usize)> {
        if bytes.get(start) != Some(&b'"') {
            return None;
        }
        let mut i = start + 1;
        let mut out = String::new();
        while i < bytes.len() {
            match bytes[i] {
                b'\\' if i + 1 < bytes.len() => {
                    match bytes[i + 1] {
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'\\' => out.push('\\'),
                        b'"' => out.push('"'),
                        b'\'' => out.push('\''),
                        _ => return None,
                    }
                    i += 2;
                }
                b'"' => return Some((out, i + 1)),
                _ => {
                    let ch = std::str::from_utf8(&bytes[i..]).ok()?.chars().next()?;
                    out.push(ch);
                    i += ch.len_utf8();
                }
            }
        }
        None
    }

    fn skip_ws(bytes: &[u8], mut i: usize) -> usize {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        i
    }

    fn extract_calls(code: &str, needle: &str, arg_index: usize, out: &mut BTreeSet<String>) {
        let bytes = code.as_bytes();
        let mut pos = 0;
        while let Some(rel) = code[pos..].find(needle) {
            let mut i = pos + rel + needle.len();
            pos = i;
            let mut found = None;
            for idx in 0..=arg_index {
                i = skip_ws(bytes, i);
                let Some((s, next)) = parse_rust_str(bytes, i) else {
                    found = None;
                    break;
                };
                if idx == arg_index {
                    found = Some(s);
                } else {
                    i = skip_ws(bytes, next);
                    if bytes.get(i) != Some(&b',') {
                        found = None;
                        break;
                    }
                    i += 1;
                }
            }
            if let Some(key) = found {
                out.insert(key);
            }
        }
    }

    fn extract_role_tuples(code: &str, out: &mut BTreeSet<String>) {
        let bytes = code.as_bytes();
        let mut pos = 0;
        while let Some(rel) = code[pos..].find("Role::") {
            let start = pos + rel + "Role::".len();
            pos = start;
            let Some(arrow) = code[start..].find("=>") else {
                continue;
            };
            let between = &code[start..start + arrow];
            if !between
                .trim()
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
            {
                continue;
            }
            let mut i = skip_ws(bytes, start + arrow + 2);
            if bytes.get(i) != Some(&b'(') {
                continue;
            }
            i = skip_ws(bytes, i + 1);
            let Some((_, next)) = parse_rust_str(bytes, i) else {
                continue;
            };
            i = skip_ws(bytes, next);
            if bytes.get(i) != Some(&b',') {
                continue;
            }
            i = skip_ws(bytes, i + 1);
            if let Some((en, _)) = parse_rust_str(bytes, i) {
                out.insert(en);
            }
        }
    }

    #[test]
    fn old_and_new_language_serde_names_round_trip() {
        for lang in Lang::ALL {
            let json = serde_json::to_string(&lang).unwrap_or_default();
            let back: Result<Lang, _> = serde_json::from_str(&json);
            assert_eq!(back.ok(), Some(lang), "{lang:?} -> {json}");
        }
        assert_eq!(serde_json::from_str::<Lang>(r#""Es""#).ok(), Some(Lang::Es));
        assert_eq!(serde_json::from_str::<Lang>(r#""En""#).ok(), Some(Lang::En));
    }
}
