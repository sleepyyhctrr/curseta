#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cursor_core::concept::Concept;
use cursor_core::pack::Files;
use cursor_core::{Error, Pack, Role};

#[test]
fn inf_expansion_is_bounded_across_the_import() {
    let pointer = Concept::sample(Role::Arrow).draw(&[32]).unwrap();
    let cursor = cursor_core::write(&pointer).unwrap();
    let inf = format!(
        "HKCU,Control Panel\\Cursors,Arrow,0,{}\n[Strings]\nlong={}",
        "%long%".repeat(256),
        "x".repeat(32 * 1024),
    );
    let files = Files::from([
        ("Arrow.cur".into(), cursor),
        ("install.inf".into(), inf.into_bytes()),
    ]);
    assert!(matches!(Pack::find(&files), Err(Error::TooLarge(_))));
}

#[cfg(target_os = "linux")]
#[test]
fn a_pack_folder_rejects_a_fifo() {
    let dir = tempfile::tempdir().unwrap();
    assert!(
        std::process::Command::new("mkfifo")
            .arg(dir.path().join("Wait.cur"))
            .status()
            .unwrap()
            .success()
    );
    assert!(
        matches!(Pack::open_folder(dir.path()), Err(Error::Pack(message))
        if message.contains("Wait.cur") && message.contains("regular file"))
    );
}
