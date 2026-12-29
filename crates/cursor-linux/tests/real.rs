#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! With the programs of a real desktop, in a session of its own. It only runs when it is asked for, and it refuses the real home:
//!
//!     PUNTEROLA_REAL=GNOME HOME=$(mktemp -d) dbus-run-session -- cargo test -p cursor-linux --test real

use cursor_core::concept::Concept;
use cursor_core::history::History;
use cursor_core::library::Library;
use cursor_core::system::{PointerSystem, State, Value};
use cursor_core::{Error, Pack, PackInfo, Role};
use cursor_linux::{LinuxPointers, Surroundings};

#[test]
fn a_real_desktop_wears_a_pack_and_gives_back_what_there_was() {
    let Ok(desktop) = std::env::var("PUNTEROLA_REAL") else {
        return;
    };
    let mut around = Surroundings::of_this_process().unwrap();
    assert!(
        around.home.starts_with(std::env::temp_dir()),
        "this is for a home that can be thrown away"
    );
    (around.desktop, around.graphical) = (desktop, true);
    let mut system = LinuxPointers::new(around.clone()).unwrap();
    let info = PackInfo {
        name: "Con espacio's ñ".into(),
        ..PackInfo::default()
    };
    let pointers = [Role::Arrow, Role::Wait]
        .map(|r| (r, Concept::sample(r).draw(&[24, 48]).unwrap()))
        .into();
    let pack = Library::open(around.home.join("packs"))
        .unwrap()
        .add(&Pack {
            info,
            pointers,
            ..Pack::default()
        })
        .unwrap();
    let history = History::open(around.home.join("history")).unwrap();

    let after = system.wardrobe().dress(&pack, true).unwrap();
    let names: Vec<&str> = after.keys().map(String::as_str).collect();
    let untouched = system.read(&names).unwrap();
    assert!(
        untouched.values().all(|v| *v == Value::Missing),
        "a new home has chosen nothing: {untouched:?}"
    );
    let first = history.apply(&mut system, "one", after.clone(), 1).unwrap();
    assert_eq!(system.read(&names).unwrap(), after);
    history.undo(&mut system, first.id).unwrap();
    assert_eq!(system.read(&names).unwrap(), untouched);

    // What the user had chosen comes back, however odd it is, and what somebody else changes is left alone.
    let odd = State::from([(
        names[0].to_owned(),
        Value::Text("Tema \"raro\" d'Íñigo \\ 2".into()),
    )]);
    let cursors = around
        .home
        .join(".icons")
        .join("Tema \"raro\" d'Íñigo \\ 2")
        .join("cursors");
    std::fs::create_dir_all(&cursors).unwrap();
    std::fs::write(cursors.join("default"), b"private fixture").unwrap();
    system.write(&odd).unwrap();
    let second = history.apply(&mut system, "two", after.clone(), 2).unwrap();
    history.undo(&mut system, second.id).unwrap();
    assert_eq!(system.read(&names).unwrap(), odd);
    let third = history.apply(&mut system, "three", after, 3).unwrap();
    system.write(&odd).unwrap();
    assert!(matches!(
        history.undo(&mut system, third.id),
        Err(Error::Conflict)
    ));
}
