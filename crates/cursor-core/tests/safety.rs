#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cursor_core::history::{History, Phase};
use cursor_core::system::{MemorySystem, PointerSystem, State, Value};
use cursor_core::{Error, Result};

const LEGACY: &str = r#"{
    "id": 1, "time": 0, "title": "Sample", "phase": "pending",
    "before": {"Arrow": {"text": "old.cur"}, "Wait": "missing"},
    "after": {"Arrow": {"text": "new.cur"}, "Wait": {"text": "busy.cur"}}
}"#;

fn text(path: &str) -> Value {
    Value::Text(path.into())
}

#[derive(Default)]
struct Interrupted {
    inner: MemorySystem,
    crash: bool,
}

impl PointerSystem for Interrupted {
    fn read(&self, names: &[&str]) -> Result<State> {
        self.inner.read(names)
    }

    fn write(&mut self, state: &State) -> Result<()> {
        if self.crash {
            let first = state.iter().next().unwrap();
            self.inner
                .write(&State::from([(first.0.clone(), first.1.clone())]))?;
            panic!("simulated process interruption");
        }
        self.inner.write(state)
    }

    fn announce(&mut self) -> Result<()> {
        self.inner.announce()
    }
}

#[test]
fn interrupted_undo_resumes_after_reopening() {
    let dir = tempfile::tempdir().unwrap();
    let history = History::open(dir.path()).unwrap();
    let mut system = Interrupted::default();
    let change = history
        .apply(
            &mut system,
            "Sample",
            State::from([
                ("Arrow".into(), text("new.cur")),
                ("Wait".into(), text("busy.cur")),
            ]),
            0,
        )
        .unwrap();
    system.crash = true;
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = history.undo(&mut system, change.id);
        }))
        .is_err()
    );
    assert_eq!(system.inner.state.keys().collect::<Vec<_>>(), ["Wait"]);
    system.crash = false;
    let history = History::open(dir.path()).unwrap();
    assert_eq!(history.list().unwrap()[0].phase, Phase::Restoring);
    history.undo(&mut system, change.id).unwrap();
    assert!(system.inner.state.is_empty());
    assert_eq!(history.list().unwrap()[0].phase, Phase::Undone);
}

#[test]
fn old_pending_record_does_not_discard_external_edits() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("00000001.json"), LEGACY).unwrap();
    let history = History::open(dir.path()).unwrap();
    let mut system = MemorySystem {
        state: State::from([
            ("Arrow".into(), text("new.cur")),
            ("Wait".into(), text("external.cur")),
        ]),
        ..MemorySystem::default()
    };
    assert!(
        matches!(history.undo(&mut system, 1), Err(Error::RestoreConflict(roles)) if roles == ["Wait"])
    );
    assert_eq!(system.state["Arrow"], text("old.cur"));
    let change = history.list().unwrap().remove(0);
    assert_eq!(change.phase, Phase::Conflict);
    // A repeat of the ordinary undo does not acknowledge the conflict shown in History.
    assert!(matches!(
        history.undo(&mut system, 1),
        Err(Error::RestoreConflict(_))
    ));
    assert!(matches!(
        history.keep_conflicts(&mut system, 1, &change.conflicts),
        Err(Error::PartlyRestored(roles)) if roles == ["Wait"]
    ));
    assert_eq!(history.list().unwrap()[0].phase, Phase::PartlyRestored);
    assert_eq!(system.state["Wait"], text("external.cur"));
}

#[test]
fn foreign_json_does_not_block_undo() {
    let dir = tempfile::tempdir().unwrap();
    let history = History::open(dir.path()).unwrap();
    let mut system = MemorySystem::default();
    let applied = history
        .apply(
            &mut system,
            "Sample",
            State::from([("Arrow".into(), text("new.cur"))]),
            0,
        )
        .unwrap();
    std::fs::write(dir.path().join("foreign.json"), b"{").unwrap();
    history.undo(&mut system, applied.id).unwrap();
    assert!(system.state.is_empty());
    assert_eq!(
        std::fs::read(dir.path().join("foreign.json.aside")).unwrap(),
        b"{"
    );
}

#[test]
fn an_unreadable_active_record_blocks_even_when_a_newer_record_is_healthy() {
    let dir = tempfile::tempdir().unwrap();
    let history = History::open(dir.path()).unwrap();
    let mut system = MemorySystem::default();
    let applied = history
        .apply(
            &mut system,
            "One",
            State::from([("Arrow".into(), text("one.cur"))]),
            0,
        )
        .unwrap();
    let newer = history
        .apply(
            &mut system,
            "Two",
            State::from([("Wait".into(), text("two.cur"))]),
            0,
        )
        .unwrap();
    let old = dir.path().join("00000001.json");
    std::fs::write(&old, b"{").unwrap();
    std::fs::write(dir.path().join(".active"), applied.id.to_string()).unwrap();
    for _ in 0..2 {
        assert!(matches!(
            history.undo(&mut system, newer.id),
            Err(Error::HistoryBlocked(_))
        ));
        assert_eq!(system.state["Wait"], text("two.cur"));
    }
    assert_eq!(history.inspect(&system).unwrap().changes, [newer]);
    assert_eq!(
        std::fs::read(dir.path().join("00000001.json.aside")).unwrap(),
        b"{"
    );
}

/// Knows which files exist, as the real ones do.
struct Shelf {
    inner: MemorySystem,
    gone: &'static str,
}

impl PointerSystem for Shelf {
    fn read(&self, names: &[&str]) -> Result<State> {
        self.inner.read(names)
    }
    fn check_resources(&self, state: &State) -> Result<()> {
        match state.values().any(|value| *value == text(self.gone)) {
            true => Err(Error::MissingResource(self.gone.into())),
            false => Ok(()),
        }
    }
    fn write(&mut self, state: &State) -> Result<()> {
        self.inner.write(state)
    }
    fn announce(&mut self) -> Result<()> {
        self.inner.announce()
    }
}

#[test]
fn a_pointer_that_was_already_broken_neither_blocks_a_change_nor_its_undo() {
    let dir = tempfile::tempdir().unwrap();
    let history = History::open(dir.path()).unwrap();
    let before = State::from([("Arrow".into(), text("gone.cur"))]);
    let mut system = Shelf {
        inner: MemorySystem {
            state: before.clone(),
            ..MemorySystem::default()
        },
        gone: "gone.cur",
    };
    let after = State::from([("Arrow".into(), text("new.cur"))]);
    let change = history.apply(&mut system, "Sample", after, 0).unwrap();
    history.undo(&mut system, change.id).unwrap();
    assert_eq!(system.inner.state, before);

    // One that goes missing later is still told, and nothing is touched.
    system.inner.state = State::from([("Arrow".into(), text("old.cur"))]);
    let after = State::from([("Arrow".into(), text("new.cur"))]);
    let change = history
        .apply(&mut system, "Sample", after.clone(), 0)
        .unwrap();
    system.gone = "old.cur";
    assert!(matches!(
        history.undo(&mut system, change.id),
        Err(Error::MissingResource(_))
    ));
    assert_eq!(system.inner.state, after);
}

#[test]
fn an_unreadable_record_can_be_left_behind() {
    let dir = tempfile::tempdir().unwrap();
    let history = History::open(dir.path()).unwrap();
    let mut system = MemorySystem::default();
    let after = State::from([("Arrow".into(), text("one.cur"))]);
    history.apply(&mut system, "One", after.clone(), 0).unwrap();
    std::fs::write(dir.path().join("00000001.json"), b"{").unwrap();
    std::fs::write(dir.path().join(".active"), b"1").unwrap();
    assert!(matches!(
        history.apply(&mut system, "Two", after.clone(), 0),
        Err(Error::HistoryBlocked(_))
    ));
    history.leave_blocked(&system).unwrap();
    assert_eq!(system.state, after, "only the records move");
    let second = history.apply(&mut system, "Two", after, 0).unwrap();
    assert_eq!(
        second.id, 2,
        "a stale Undo must not refer to another change"
    );
    assert_eq!(
        std::fs::read(dir.path().join("00000001.json.aside.left")).unwrap(),
        b"{"
    );
}

#[test]
fn going_home_needs_neither_file_but_stops_at_a_later_change() {
    let dir = tempfile::tempdir().unwrap();
    let history = History::open(dir.path()).unwrap();
    let state = |arrow: &str, hand: &str| {
        State::from([("Arrow".into(), text(arrow)), ("Hand".into(), text(hand))])
    };
    let original = state("gone.cur", "kept.cur");
    let mut system = Shelf {
        inner: MemorySystem {
            state: original.clone(),
            ..MemorySystem::default()
        },
        gone: "",
    };
    let worn = state("new.cur", "hand.cur");
    history
        .apply(&mut system, "Sample", worn.clone(), 0)
        .unwrap();
    system.gone = "gone.cur";
    let home = |system: &mut Shelf, seen: &State| {
        history.apply_from_history(system, "Home", 0, seen, |_| Ok(original.clone()))
    };

    // Somebody changed one after the window was drawn.
    let external = state("new.cur", "external.cur");
    system.inner.state = external.clone();
    assert!(matches!(home(&mut system, &worn), Err(Error::Conflict)));
    assert_eq!(system.inner.state, external);
    assert_eq!(history.list().unwrap().len(), 1);

    system.inner.state = worn.clone();
    let (change, missing) = home(&mut system, &worn).unwrap().unwrap();
    assert_eq!(system.inner.state, original);
    assert_eq!(missing.into_iter().collect::<Vec<_>>(), ["Arrow"]);
    // And it can be taken back, also when the file of the pack is the one that has gone.
    system.gone = "new.cur";
    history.undo(&mut system, change.id).unwrap();
    assert_eq!(system.inner.state, worn);
}

#[test]
fn a_change_from_outside_while_going_home_is_kept() {
    /// Somebody else writes the second pointer just after the first one is restored.
    struct Meddled(MemorySystem, bool);
    impl PointerSystem for Meddled {
        fn read(&self, names: &[&str]) -> Result<State> {
            self.0.read(names)
        }
        fn write(&mut self, state: &State) -> Result<()> {
            self.0.write(state)?;
            if std::mem::take(&mut self.1) {
                self.0.state.insert("Hand".into(), text("external.cur"));
            }
            Ok(())
        }
        fn announce(&mut self) -> Result<()> {
            Ok(())
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let history = History::open(dir.path()).unwrap();
    let state =
        |name: &str| State::from([("Arrow".into(), text(name)), ("Hand".into(), text(name))]);
    let mut system = Meddled(
        MemorySystem {
            state: state("a.cur"),
            ..MemorySystem::default()
        },
        true,
    );
    let result = history.apply_from_history(&mut system, "Home", 0, &state("a.cur"), |_| {
        Ok(state("o.cur"))
    });
    assert!(result.is_err());
    assert_eq!(system.0.state["Hand"], text("external.cur"));
    assert_eq!(system.0.state["Arrow"], text("a.cur"));
    let change = history.list().unwrap().remove(0);
    assert_eq!(change.phase, Phase::Conflict);
    assert_eq!(change.conflicts.into_iter().collect::<Vec<_>>(), ["Hand"]);
}

#[test]
fn an_interrupted_change_ends_even_if_the_file_of_before_has_gone() {
    let dir = tempfile::tempdir().unwrap();
    let pending = r#"{
        "id": 1, "time": 0, "title": "Sample", "phase": "pending",
        "before": {"Arrow": {"text": "old.cur"}}, "after": {"Arrow": {"text": "new.cur"}}
    }"#;
    std::fs::write(dir.path().join("00000001.json"), pending).unwrap();
    let history = History::open(dir.path()).unwrap();
    let mut system = Shelf {
        inner: MemorySystem {
            state: State::from([("Arrow".into(), text("new.cur"))]),
            ..MemorySystem::default()
        },
        gone: "old.cur",
    };
    history.undo(&mut system, 1).unwrap();
    assert_eq!(system.inner.state["Arrow"], text("old.cur"));
    let change = history.list().unwrap().remove(0);
    assert_eq!(change.phase, Phase::Undone);
    assert_eq!(change.lost.into_iter().collect::<Vec<_>>(), ["Arrow"]);
}

#[test]
fn a_file_that_goes_while_an_interrupted_change_ends_does_not_stop_it() {
    /// The file is there the first time that it is looked for, and no more.
    struct Fleeting(MemorySystem, std::cell::Cell<usize>);
    impl PointerSystem for Fleeting {
        fn read(&self, names: &[&str]) -> Result<State> {
            self.0.read(names)
        }
        fn check_resources(&self, _: &State) -> Result<()> {
            self.1.set(self.1.get() + 1);
            match self.1.get() {
                1 => Ok(()),
                _ => Err(Error::MissingResource("old.cur".into())),
            }
        }
        fn write(&mut self, state: &State) -> Result<()> {
            self.0.write(state)
        }
        fn announce(&mut self) -> Result<()> {
            self.0.announce()
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let pending = r#"{
        "id": 1, "time": 0, "title": "Sample", "phase": "pending",
        "before": {"Arrow": {"text": "old.cur"}}, "after": {"Arrow": {"text": "new.cur"}}
    }"#;
    std::fs::write(dir.path().join("00000001.json"), pending).unwrap();
    let mut system = Fleeting(
        MemorySystem {
            state: State::from([("Arrow".into(), text("new.cur"))]),
            ..MemorySystem::default()
        },
        std::cell::Cell::new(0),
    );
    let history = History::open(dir.path()).unwrap();
    history.undo(&mut system, 1).unwrap();
    assert_eq!(system.0.state["Arrow"], text("old.cur"));
    let change = history.list().unwrap().remove(0);
    assert_eq!(change.phase, Phase::Undone);
    assert_eq!(change.lost.into_iter().collect::<Vec<_>>(), ["Arrow"]);
}
