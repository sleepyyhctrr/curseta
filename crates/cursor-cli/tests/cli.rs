#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::path::Path;
use std::process::{Command, Output};

fn curseta(args: &[&Path]) -> Output {
    let binary = std::env::var_os("CURSETA_TEST_BIN")
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_curseta").into());
    Command::new(binary).args(args).output().unwrap()
}
fn said(output: &Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn from_the_preset_to_the_library_and_back() {
    let temp = tempfile::tempdir().unwrap();
    let preset = temp.path().join("concept.json");
    std::fs::write(&preset, include_bytes!("../../../presets/concept.json")).unwrap();
    let set = temp.path().join("Conceptos de Íñigo");
    assert_eq!(
        said(&curseta(&["concept".as_ref(), &preset, &set]))
            .lines()
            .count(),
        17
    );
    assert!(
        said(&curseta(&["inspect".as_ref(), &set.join("Arrow.cur")]))
            .contains("48x48 hotspot (7, 4)")
    );
    assert!(
        said(&curseta(&["inspect".as_ref(), &set.join("Wait.ani")]))
            .contains("one round takes 1200 ms")
    );
    assert!(
        said(&curseta(&["pack".as_ref(), &set])).contains("licence: unknown\n  17 of 17 roles")
    );
    assert!(said(&curseta(&["rehearse".as_ref(), &set])).ends_with("exactly as it was\n"));
    let library = temp.path().join("library");
    let kept = said(&curseta(&["import".as_ref(), &set, &library]));
    assert!(Path::new(kept.trim()).join("pack.json").is_file());

    // Nothing that was there is written over.
    let again = curseta(&["concept".as_ref(), &preset, &set]);
    assert_eq!(again.status.code(), Some(1));
}

#[test]
fn mistakes_are_told_and_do_not_crash() {
    let temp = tempfile::tempdir().unwrap();
    let broken = temp.path().join("x.cur");
    std::fs::write(&broken, [0, 0, 2, 0]).unwrap();
    let nothing = temp.path().join("nothing");
    for args in [
        ["inspect".as_ref(), broken.as_path()],
        ["pack".as_ref(), nothing.as_path()],
    ] {
        let output = curseta(&args);
        assert_eq!(output.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&output.stderr).starts_with("curseta: "));
    }
    assert_eq!(curseta(&[]).status.code(), Some(2));
}
