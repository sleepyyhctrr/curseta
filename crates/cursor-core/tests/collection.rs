#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::fs;
use std::io::{Cursor, Write};
use std::path::Path;

use cursor_core::catalogue::Style;
use cursor_core::collection::{Collection, FACE, FACES, Included};
use cursor_core::concept::Concept;
use cursor_core::library::Library;
use cursor_core::{Role, write};
use sha2::{Digest, Sha256};

const REQUIRED: [Role; 9] = [
    Role::Arrow,
    Role::Hand,
    Role::IBeam,
    Role::Wait,
    Role::AppStarting,
    Role::SizeNS,
    Role::SizeWE,
    Role::SizeNWSE,
    Role::SizeNESW,
];

fn write_index(root: &Path, format: u32, pack: &Included) {
    let index = serde_json::json!({"format": format, "packs": [pack]});
    fs::write(root.join("index.json"), index.to_string()).unwrap();
}

fn fixture(root: &Path) -> Included {
    let data = write(&Concept::sample(Role::Arrow).draw(&[32]).unwrap()).unwrap();
    let mut tar = tar::Builder::new(Vec::new());
    for (name, data) in [
        ("Arrow.cur", data.as_slice()),
        ("LICENSE", b"Fabricated licence for the test." as &[u8]),
    ] {
        let mut header = tar::Header::new_ustar();
        header.set_mode(0o644);
        header.set_size(data.len() as u64);
        tar.append_data(&mut header, name, data).unwrap();
    }
    let plain = tar.into_inner().unwrap();
    let mut xz =
        lzma_rust2::XzWriter::new(Vec::new(), lzma_rust2::XzOptions::with_preset(1)).unwrap();
    xz.write_all(&plain).unwrap();
    let packed = xz.finish().unwrap();
    fs::write(root.join("sample.tar.xz"), &packed).unwrap();
    Included {
        id: "sample".into(),
        family: "Fabricated".into(),
        variant: "Light".into(),
        author: "Test artist".into(),
        license: "CC0-1.0".into(),
        page: "https://example.test/project".into(),
        source: "https://example.test/release/sample".into(),
        source_sha256: "0".repeat(64),
        style: Style::Minimal,
        swatch: "#eeeeee".into(),
        sha256: Sha256::digest(packed)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
    }
}

#[test]
fn rejects_a_damaged_archive() {
    let root = tempfile::tempdir().unwrap();
    let data = fixture(root.path());
    write_index(root.path(), 1, &data);
    let collection = Collection::open(root.path()).unwrap();
    let pack = collection.pack(&collection.packs()[0]).unwrap();
    assert_eq!(pack.info.name, "Fabricated Light");
    assert_eq!(pack.info.author, Some(data.author.clone()));
    assert_eq!(
        pack.license_text.as_deref(),
        Some("Fabricated licence for the test.")
    );
    let path = root.path().join("sample.tar.xz");
    let mut broken = fs::read(&path).unwrap();
    broken[10] ^= 1;
    fs::write(&path, broken).unwrap();
    assert!(
        collection
            .pack(&data)
            .unwrap_err()
            .to_string()
            .contains("damaged included pack")
    );
}

#[test]
fn rejects_an_invalid_id_and_another_index_version() {
    let root = tempfile::tempdir().unwrap();
    let mut data = fixture(root.path());
    write_index(root.path(), 2, &data);
    assert!(
        Collection::open(root.path())
            .unwrap_err()
            .to_string()
            .contains("another version")
    );
    data.id = "../sample".into();
    write_index(root.path(), 1, &data);
    assert!(
        Collection::open(root.path())
            .unwrap_err()
            .to_string()
            .contains("invalid name")
    );
}

#[test]
fn every_shipped_pack_opens_and_installs() {
    let Some(root) = std::env::var_os("PUNTEROLA_TEST_PACKS") else {
        return;
    };
    let root = Path::new(&root);
    let collection = Collection::open(root).unwrap();
    assert!(!collection.packs().is_empty());
    assert!(root.join("NOTICE").is_file());
    assert!(root.join("licenses").is_dir());
    let temp = tempfile::tempdir().unwrap();
    let library = Library::open(temp.path().join("library")).unwrap();
    for included in collection.packs() {
        let picture = collection.picture(included).unwrap();
        let mut png = png::Decoder::new(Cursor::new(picture)).read_info().unwrap();
        assert_eq!(
            png.info().size(),
            (FACE * FACES.len() as u32, FACE),
            "{}",
            included.id
        );
        let mut pixels = vec![0; png.output_buffer_size().unwrap()];
        let frame = png.next_frame(&mut pixels).unwrap();
        assert_eq!(frame.color_type, png::ColorType::Rgba);
        for (face, role) in FACES.into_iter().enumerate() {
            let left = face * FACE as usize * 4;
            assert!(
                pixels.chunks_exact(frame.line_size).any(|line| {
                    line[left..left + FACE as usize * 4]
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .any(|pixel| pixel[3] != 0)
                }),
                "{} has an empty face for {}",
                included.id,
                role.name()
            );
        }
        let pack = collection
            .pack(included)
            .unwrap_or_else(|e| panic!("{}: {e}", included.id));
        for role in REQUIRED {
            assert!(
                pack.pointers.contains_key(&role),
                "{}: {}",
                included.id,
                role.name()
            );
        }
        assert!(
            pack.license_text
                .as_ref()
                .is_some_and(|text| !text.trim().is_empty())
        );
        let installed = library
            .add(&pack)
            .unwrap_or_else(|e| panic!("{}: {e}", included.id));
        assert!(installed.folder.join("pack.json").is_file());
    }
}
