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
