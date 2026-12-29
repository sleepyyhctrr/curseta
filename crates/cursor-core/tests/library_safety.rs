#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cursor_core::concept::Concept;
use cursor_core::library::Library;
use cursor_core::{Error, Pack, PackInfo, Role};

fn sample() -> Pack {
    Pack {
        info: PackInfo {
            name: "Sample".into(),
            ..PackInfo::default()
        },
        pointers: [(
            Role::Arrow,
            Concept::sample(Role::Arrow).draw(&[32]).unwrap(),
        )]
        .into(),
        ..Pack::default()
    }
}

#[test]
fn missing_pack_file_is_rejected_before_application() {
    let dir = tempfile::tempdir().unwrap();
    let pack = Library::open(dir.path()).unwrap().add(&sample()).unwrap();
    std::fs::remove_file(pack.folder.join("Arrow.cur")).unwrap();
    let missing = pack.folder.join("Arrow.cur");
    assert!(matches!(pack.windows_state(), Err(Error::MissingResource(path)) if path == missing));
}
