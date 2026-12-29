#![cfg(windows)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! All of this happens in a key of its own, which is removed at the end. The pointers of the user are only read.

use std::sync::atomic::{AtomicUsize, Ordering};

use cursor_core::concept::Concept;
use cursor_core::history::History;
use cursor_core::library::Library;
use cursor_core::system::{PointerSystem, State, Value};
use cursor_core::{Error, Pack, PackInfo, Role};
use cursor_windows::WindowsPointers;
use windows_registry::CURRENT_USER;

static TOLD: AtomicUsize = AtomicUsize::new(0);

struct Place(String);
impl Place {
    fn new(name: &str) -> Self {
        Self(format!(
            r"Software\Punterola-test-{}-{name}",
            std::process::id()
        ))
    }
    fn open(&self) -> WindowsPointers {
        WindowsPointers::at(&self.0, || {
            TOLD.fetch_add(1, Ordering::Relaxed);
            Ok(())
        })
        .unwrap()
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        let _ = CURRENT_USER.remove_tree(&self.0);
    }
}

#[test]
fn a_pack_is_applied_and_everything_comes_back_with_its_type() {
    let place = Place::new("pack");
    let temp = tempfile::tempdir().unwrap();
    let mut pointers = place.open();
    let arrow = r"%SystemRoot%\cursors\aero_arrow.cur";
    let previous = temp.path().join("mano ñ.cur");
    std::fs::write(&previous, b"private fixture").unwrap();
    let before = State::from([
        ("Arrow".into(), Value::Expand(arrow.into())),
        (
            "Hand".into(),
            Value::Text(previous.to_str().unwrap().into()),
        ),
        ("IBeam".into(), Value::Text(String::new())),
        (String::new(), Value::Text("Mi esquema".into())),
        ("Scheme Source".into(), Value::Number(2)),
        ("CursorBaseSize".into(), Value::Number(48)),
    ]);
    pointers.write(&before).unwrap();

    let pack = Pack {
        info: PackInfo {
            name: "Conceptos ñ".into(),
            ..PackInfo::default()
        },
        pointers: [Role::Arrow, Role::Wait]
            .map(|r| (r, Concept::sample(r).draw(&[32]).unwrap()))
            .into(),
        ..Pack::default()
    };
    let kept = Library::open(temp.path().join("Biblioteca ñ"))
        .unwrap()
        .add(&pack)
        .unwrap();
    let history = History::open(temp.path().join("history")).unwrap();
    let change = history
        .apply(&mut pointers, "Conceptos", kept.windows_state().unwrap(), 1)
        .unwrap();
    let now = place
        .open()
        .read(&["Arrow", "Wait", "Hand", "CursorBaseSize"])
        .unwrap();
    let Value::Text(file) = &now["Arrow"] else {
        panic!("{now:?}")
    };
    assert!(std::path::Path::new(file).is_file());
    assert_eq!(
        now["CursorBaseSize"],
        Value::Number(48),
        "the size is of the user"
    );
    assert_eq!(TOLD.load(Ordering::Relaxed), 1);

    history.undo(&mut pointers, change.id).unwrap();
    let names: Vec<&str> = before.keys().map(String::as_str).collect();
    assert_eq!(pointers.read(&names).unwrap(), before);
    assert_eq!(
        pointers
            .read(&["Wait", "Person"])
            .unwrap()
            .into_values()
            .collect::<Vec<_>>(),
        [Value::Missing, Value::Missing]
    );
}

#[test]
fn a_value_that_could_not_be_given_back_stops_everything() {
    let place = Place::new("odd");
    let temp = tempfile::tempdir().unwrap();
    let mut pointers = place.open();
    CURRENT_USER
        .create(&place.0)
        .unwrap()
        .set_bytes("Arrow", windows_registry::Type::Bytes, &[1, 2, 3])
        .unwrap();
    let history = History::open(temp.path()).unwrap();
    let after = State::from([
        ("Arrow".into(), Value::Text("a.cur".into())),
        ("Hand".into(), Value::Text("h.cur".into())),
    ]);
    assert!(matches!(
        history.apply(&mut pointers, "x", after, 1),
        Err(Error::System(_))
    ));
    assert_eq!(pointers.read(&["Hand"]).unwrap()["Hand"], Value::Missing);
    assert!(history.list().unwrap().is_empty());
}

#[test]
fn undo_reports_the_missing_file_and_preserves_the_active_cursor() {
    let place = Place::new("missing");
    let dir = tempfile::tempdir().unwrap();
    let mut system = WindowsPointers::at(&place.0, || Ok(())).unwrap();
    let history = History::open(dir.path().join("history")).unwrap();
    let old = dir.path().join("old.cur");
    let new = dir.path().join("new.cur");
    let arrow = |path: &std::path::Path| {
        State::from([("Arrow".into(), Value::Text(path.to_str().unwrap().into()))])
    };
    for file in [&old, &new] {
        std::fs::write(file, b"private fixture").unwrap();
    }
    system.write(&arrow(&old)).unwrap();
    let change = history.apply(&mut system, "New", arrow(&new), 0).unwrap();
    std::fs::remove_file(&old).unwrap();
    assert!(
        matches!(history.undo(&mut system, change.id), Err(Error::MissingResource(path)) if path == old)
    );
    assert_eq!(system.read(&["Arrow"]).unwrap(), arrow(&new));
}

/// Only looks: whatever this computer has, it can be understood, and so it could be given back.
#[test]
fn the_real_settings_are_understood() {
    let mut names: Vec<&str> = Role::ALL.iter().map(|r| r.name()).collect();
    names.extend(["", "Scheme Source", "CursorBaseSize"]);
    let state = WindowsPointers::of_this_user()
        .unwrap()
        .read(&names)
        .unwrap();
    assert_eq!(state.len(), 20);
}
