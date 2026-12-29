//! The icon and version that Windows shows for the program, and the static
//! lookup tables for the bundled interface translations.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io;
use std::path::Path;

const TRANSLATIONS: &[(&str, &str)] = &[
    ("De", "de"),
    ("Fr", "fr"),
    ("It", "it"),
    ("PtBr", "pt-BR"),
    ("Pl", "pl"),
    ("Tr", "tr"),
    ("Ja", "ja"),
    ("Ko", "ko"),
    ("ZhHans", "zh-Hans"),
    ("ZhHant", "zh-Hant"),
    ("Ru", "ru"),
];

fn generate_translations() -> io::Result<()> {
    let out_dir = std::env::var_os("OUT_DIR")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "OUT_DIR not set"))?;
    let mut code = String::from(
        "fn lookup(lang: Lang, key: &str) -> Option<&'static str> {\n    match lang {\n        Lang::Es | Lang::En => None,\n",
    );

    for (variant, file) in TRANSLATIONS {
        let rel = format!("i18n/{file}.txt");
        println!("cargo:rerun-if-changed={rel}");
        let raw = std::fs::read_to_string(&rel)?;
        let text = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
        let mut entries = BTreeMap::new();
        for (index, line) in text.lines().enumerate() {
            if line.is_empty() {
                continue;
            }
            let (key, value) = line.split_once('\t').ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("{rel}:{}: expected one tab separator", index + 1),
                )
            })?;
            if value.contains('\t') || key.is_empty() || value.is_empty() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("{rel}:{}: malformed translation line", index + 1),
                ));
            }
            let key = key.replace("\\n", "\n");
            let value = value.replace("\\n", "\n");
            if entries.insert(key.clone(), value).is_some() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("{rel}:{}: duplicate key {key:?}", index + 1),
                ));
            }
        }
        let _ = writeln!(code, "        Lang::{variant} => match key {{");
        for (key, value) in entries {
            let _ = writeln!(code, "            {key:?} => Some({value:?}),");
        }
        code.push_str("            _ => None,\n        },\n");
    }

    code.push_str("    }\n}\n");
    let dest = Path::new(&out_dir).join("i18n.rs");
    std::fs::write(dest, code)
}

fn main() -> io::Result<()> {
    generate_translations()?;
    println!("cargo:rerun-if-changed=assets/punterola.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return Ok(());
    }
    winresource::WindowsResource::new()
        .set_icon("assets/punterola.ico")
        .set("ProductName", "Punterola (pre-alpha)")
        .set("FileDescription", "Punterola")
        .set("CompanyName", "Nirela")
        .set("LegalCopyright", "MIT License")
        .compile()
}
