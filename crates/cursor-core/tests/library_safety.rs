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
fn own_details_keep_paths_credit_and_identity_and_reject_stale_edits() {
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path()).unwrap();
    let mut imported = sample();
    imported.info.author = Some("Original author".into());
    imported
        .info
        .mixed
        .insert(Role::Arrow, imported.info.credit(Role::Arrow));
    let source = library.add(&imported).unwrap();
    let mut details = source.details();
    details.author = Some("Local author".into());
    assert!(library.edit_details(&source, details.clone()).is_err());
    assert_eq!(library.list().unwrap(), std::slice::from_ref(&source));

    let mix = library.mix(&source, Role::Arrow, &source, "Mine").unwrap();
    let before = mix.windows_state().unwrap();
    let original_details = mix.details();
    details.name = "Renamed".into();
    details.license = Some("MIT".into());
    let saved = library.edit_details(&mix, details).unwrap();
    assert_eq!(saved.folder, mix.folder);
    assert_eq!(saved.windows_state().unwrap(), before);
    assert_eq!(saved.info.mixed, mix.info.mixed);
    assert_eq!(
        library.mix(&source, Role::Arrow, &source, "Mine").unwrap(),
        saved
    );
    assert!(matches!(
        library.edit_details(&mix, original_details.clone()),
        Err(Error::Conflict)
    ));
    assert_eq!(library.edit_details(&saved, original_details).unwrap(), mix);
}

#[test]
fn missing_pack_file_is_rejected_before_application() {
    let dir = tempfile::tempdir().unwrap();
    let pack = Library::open(dir.path()).unwrap().add(&sample()).unwrap();
    std::fs::remove_file(pack.folder.join("Arrow.cur")).unwrap();
    let missing = pack.folder.join("Arrow.cur");
    assert!(matches!(pack.windows_state(), Err(Error::MissingResource(path)) if path == missing));
}

#[test]
fn publication_does_not_overwrite_an_unrecognized_folder() {
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path()).unwrap();
    let pack = library.add(&sample()).unwrap();
    std::fs::remove_file(pack.folder.join("pack.json")).unwrap();
    let path = pack.folder.join("Arrow.cur");
    std::fs::write(&path, b"external").unwrap();
    assert!(library.add(&sample()).is_err());
    assert_eq!(std::fs::read(path).unwrap(), b"external");
}

#[test]
fn old_pack_cards_remain_readable_and_exchange_can_resume() {
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path()).unwrap();
    let previous = library.add(&sample()).unwrap();
    let old_card = r#"{"info":{"name":"Sample"},"files":{"Arrow":"Arrow.cur"}}"#;
    std::fs::write(previous.folder.join("pack.json"), old_card).unwrap();
    assert_eq!(library.list().unwrap(), std::slice::from_ref(&previous));

    let mut pack = sample();
    pack.info.name = "New".into();
    let new = library.add(&pack).unwrap();
    library.remove(&previous).unwrap();
    let previous_card = previous.folder.join("pack.json");
    let obstruction = new.folder.join("removed.json");
    std::fs::write(&obstruction, b"other").unwrap();

    let switch = || library.exchange(Some(&new.folder), Some(&previous.folder), || Ok(false));
    assert!(switch().is_err());
    assert!(previous_card.is_file(), "the first rename already happened");
    assert_eq!(std::fs::read(&obstruction).unwrap(), b"other");
    std::fs::remove_file(obstruction).unwrap();
    switch().unwrap();
    switch().unwrap();
    assert_eq!(library.list().unwrap(), [previous]);
}

#[test]
fn concurrent_imports_publish_one_complete_card() {
    let dir = tempfile::tempdir().unwrap();
    let start = std::sync::Barrier::new(4);
    std::thread::scope(|threads| {
        let jobs: Vec<_> = (0..4)
            .map(|_| {
                threads.spawn(|| {
                    let library = Library::open(dir.path()).unwrap();
                    let pack = sample();
                    start.wait();
                    library.add(&pack).unwrap()
                })
            })
            .collect();
        let packs: Vec<_> = jobs.into_iter().map(|job| job.join().unwrap()).collect();
        assert!(packs.iter().all(|pack| *pack == packs[0]));
        assert!(packs[0].pointer(Role::Arrow).is_some());
        assert_eq!(
            Library::open(dir.path()).unwrap().list().unwrap(),
            packs[..1]
        );
    });
}

#[test]
fn a_prepared_pack_is_not_in_the_library_until_it_is_committed() {
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path()).unwrap();
    let pointer = cursor_core::concept::Concept::sample(Role::Arrow)
        .draw(&[32])
        .unwrap();
    let pack = Pack {
        info: cursor_core::PackInfo {
            name: "Sample".into(),
            ..Default::default()
        },
        pointers: std::collections::BTreeMap::from([(Role::Arrow, pointer)]),
        ..Pack::default()
    };
    drop(library.prepare_add(&pack).unwrap());
    assert_eq!(folders(dir.path()), 0);

    let first = library.prepare_add(&pack).unwrap();
    let second = library.prepare_add(&pack).unwrap();
    assert!(library.list().unwrap().is_empty());
    let kept = library.commit_add(first).unwrap();
    assert_eq!(library.commit_add(second).unwrap(), kept);
    assert!(kept.has_contents(&pack));
    assert_eq!(library.list().unwrap(), [kept]);

    let other = tempfile::tempdir().unwrap();
    let elsewhere = Library::open(other.path()).unwrap();
    assert!(
        elsewhere
            .commit_add(library.prepare_add(&pack).unwrap())
            .is_err()
    );
}

fn folders(root: &std::path::Path) -> usize {
    std::fs::read_dir(root)
        .unwrap()
        .filter(|entry| entry.as_ref().unwrap().path().is_dir())
        .count()
}

#[test]
fn what_a_dead_program_was_preparing_is_removed_but_not_that_of_a_living_one() {
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path()).unwrap();
    let kept = library.add(&sample()).unwrap();
    let dead = dir.path().join(".staging-1-0");
    std::fs::create_dir(&dead).unwrap();
    std::fs::write(dead.join("Arrow.cur"), b"half").unwrap();

    let mut other = sample();
    other.info.name = "Other".into();
    let living = library.prepare_add(&other).unwrap();
    // Another window opens. It cannot tell one from the other, so it leaves both.
    let second = Library::open(dir.path()).unwrap();
    assert_eq!(folders(dir.path()), 3);
    let other = second.commit_add(living).unwrap();
    assert!(dead.is_dir());

    let third = Library::open(dir.path()).unwrap();
    assert!(!dead.exists());
    assert_eq!(third.list().unwrap(), [other, kept]);
}
