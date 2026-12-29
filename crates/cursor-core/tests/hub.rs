#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use cursor_core::concept::Concept;
use cursor_core::history::{History, Phase};
use cursor_core::library::Library;
use cursor_core::pack::Files;
use cursor_core::system::{MemorySystem, PointerSystem, State, Value};
use cursor_core::{Error, Pack, PackInfo, Role, inf, write};

fn pointer(role: Role) -> Vec<u8> {
    write(&Concept::sample(role).draw(&[32]).unwrap()).unwrap()
}
fn text(value: &str) -> Value {
    Value::Text(value.into())
}
fn desktop() -> MemorySystem {
    let mut system = MemorySystem::default();
    system.state.insert(
        "Arrow".into(),
        Value::Expand(r"%SystemRoot%\cursors\aero_arrow.cur".into()),
    );
    system.state.insert(String::new(), text("Windows Default"));
    system
        .state
        .insert("CursorBaseSize".into(), Value::Number(48));
    system
}

const INF: &str = r#"[Version]
signature="$CHICAGO$"
[Scheme.Reg]
HKCU,"Control Panel\Cursors\Schemes","%SCHEME_NAME%",,"%10%\%CUR_DIR%\%pointer%,%10%\%CUR_DIR%\%help%,,%10%\%CUR_DIR%\%busy%"
[Strings]
CUR_DIR = "Cursors\Café"
SCHEME_NAME = "Café con leche"
pointer = "raro.cur"
help = "Ayuda.cur"
busy = "gira.ani"
"#;

#[test]
fn the_inf_says_which_file_is_each_role() {
    let utf16: Vec<u8> = [0xFF, 0xFE]
        .into_iter()
        .chain(INF.encode_utf16().flat_map(u16::to_le_bytes))
        .collect();
    let western: Vec<u8> = INF.chars().map(|c| c as u8).collect();
    for data in [INF.as_bytes(), &utf16, &western] {
        let scheme = inf::read(data);
        assert_eq!(scheme.name.as_deref(), Some("Café con leche"));
        assert_eq!(
            scheme
                .files
                .iter()
                .map(|(r, f)| (*r, f.as_str()))
                .collect::<Vec<_>>(),
            [
                (Role::Arrow, "raro.cur"),
                (Role::Help, "Ayuda.cur"),
                (Role::Wait, "gira.ani")
            ]
        );
    }
    let single =
        inf::read(br#"HKCU,"Control Panel\Cursors",Hand,0x00020000,"%10%\Cursors\x\link.cur""#);
    assert_eq!(single.files[&Role::Hand], "link.cur");
    assert_eq!(inf::read(&[0xFF, 0xFE, 0x5B]), inf::Scheme::default());
}

#[test]
fn a_windows_pack_is_understood_with_its_licence() {
    let mut files = Files::new();
    files.insert(
        "Pack/LICENSE".into(),
        b"GNU GENERAL PUBLIC LICENSE\n Version 3, 29 June 2007".to_vec(),
    );
    files.insert("Pack/Azul/install.inf".into(), INF.as_bytes().to_vec());
    files.insert("Pack/Azul/RARO.cur".into(), pointer(Role::Arrow));
    files.insert("Pack/Azul/gira.ani".into(), pointer(Role::Wait));
    files.insert("Pack/Azul/Link.cur".into(), pointer(Role::Hand));
    files.insert("Pack/Azul/Help.cur".into(), b"broken".to_vec());
    files.insert("Pack/Rojo/Pointer.cur".into(), pointer(Role::Arrow));
    let packs = Pack::find(&files).unwrap();
    assert_eq!(
        packs
            .iter()
            .map(|p| p.info.name.as_str())
            .collect::<Vec<_>>(),
        ["Café con leche", "Rojo"]
    );
    let blue = &packs[0];
    assert_eq!(
        blue.pointers.keys().copied().collect::<Vec<_>>(),
        [Role::Arrow, Role::Wait, Role::Hand]
    );
    assert!(blue.pointers[&Role::Wait].is_animated());
    assert_eq!(blue.info.license.as_deref(), Some("GPL-3.0"));
    assert_eq!(blue.info.author, None, "what is not known is not made up");
    assert_eq!(blue.problems.len(), 1);
    assert!(matches!(Pack::find(&Files::new()), Err(Error::Pack(_))));
}

#[test]
fn a_linux_theme_takes_the_rest_from_its_parent() {
    let xcursor = |side: u8| {
        let mut f = b"Xcur".to_vec();
        for v in [
            16,
            0x1_0000,
            1,
            0xfffd_0002,
            8,
            28,
            36,
            0xfffd_0002,
            8,
            1,
            8,
            8,
            0,
            0,
            0,
        ] {
            f.extend_from_slice(&u32::to_le_bytes(v));
        }
        f.extend(vec![side; 256]);
        f
    };
    let mut files = Files::new();
    files.insert(
        "dark/index.theme".into(),
        b"[Icon Theme]\nName=Dark\nAuthor=Ana\n".to_vec(),
    );
    files.insert("dark/cursors/default".into(), xcursor(255));
    files.insert("dark/cursors/pointer".into(), xcursor(255));
    files.insert(
        "left/index.theme".into(),
        b"[Icon Theme]\nName = Left\nInherits=dark\n".to_vec(),
    );
    files.insert("left/cursors/default".into(), xcursor(9));
    let packs = Pack::find(&files).unwrap();
    assert_eq!(
        packs
            .iter()
            .map(|p| (p.info.name.as_str(), p.info.author.as_deref()))
            .collect::<Vec<_>>(),
        [("Dark", Some("Ana")), ("Left", None)]
    );
    assert_eq!(packs[1].pointers.len(), 2);
    assert_ne!(
        packs[1].pointers[&Role::Arrow],
        packs[0].pointers[&Role::Arrow]
    );
    assert_eq!(
        packs[1].pointers[&Role::Hand],
        packs[0].pointers[&Role::Hand]
    );
}

#[test]
fn names_mean_other_things_in_linux() {
    assert_eq!(Role::guess("pointer", true).map(|g| g.0), Some(Role::Hand));
    assert_eq!(
        Role::guess("Pointer", false).map(|g| g.0),
        Some(Role::Arrow)
    );
    assert_eq!(
        Role::guess("Diagonal Resize 1", false).map(|g| g.0),
        Some(Role::SizeNWSE)
    );
    assert_eq!(
        Role::guess("left_ptr", true).map(|g| g.0),
        Some(Role::Arrow)
    );
    assert_eq!(Role::guess("nothing", false), None);
}

#[test]
fn the_library_keeps_packs_in_folders_with_spaces_and_accents() {
    let temp = tempfile::tempdir().unwrap();
    let from = temp.path().join("Descargas de Íñigo/Mi pack ñ");
    std::fs::create_dir_all(&from).unwrap();
    std::fs::write(from.join("Arrow.cur"), pointer(Role::Arrow)).unwrap();
    std::fs::write(from.join("punterola.json"), r#"{"name":"Año / nuevo: ..","author":"Íñigo","license":"MIT","source":"https://example.invalid"}"#).unwrap();
    let packs = Pack::open_folder(&from).unwrap();
    let library = Library::open(temp.path().join("Biblioteca ñ")).unwrap();
    let kept = library.add(&packs[0]).unwrap();
    assert_eq!(
        library.add(&packs[0]).unwrap(),
        kept,
        "the same pack twice is one"
    );
    assert_eq!(library.list().unwrap(), std::slice::from_ref(&kept));
    assert!(kept.folder.starts_with(temp.path()));

    let state = kept.windows_state().unwrap();
    assert_eq!(
        state.len(),
        19,
        "17 roles, the scheme and where it comes from"
    );
    assert_eq!(
        state["Arrow"],
        text(kept.folder.join("Arrow.cur").to_str().unwrap())
    );
    assert_eq!(
        state["Hand"],
        Value::Expand(r"%SystemRoot%\cursors\aero_link.cur".into())
    );
    assert!(!state.contains_key("CursorBaseSize"));

    // A card that points outside is not a pack.
    let card = std::fs::read_to_string(kept.folder.join("pack.json"))
        .unwrap()
        .replace("Arrow.cur", "../../secret.cur");
    std::fs::write(kept.folder.join("pack.json"), card).unwrap();
    assert!(library.list().unwrap().is_empty());
}

#[test]
#[cfg(unix)]
fn links_are_followed_only_inside_of_the_pack() {
    let temp = tempfile::tempdir().unwrap();
    let theme = temp.path().join("theme/cursors");
    std::fs::create_dir_all(&theme).unwrap();
    std::fs::write(theme.join("left_ptr.cur"), pointer(Role::Arrow)).unwrap();
    std::os::unix::fs::symlink("left_ptr.cur", theme.join("Hand.cur")).unwrap();
    std::fs::write(temp.path().join("outside.cur"), pointer(Role::Wait)).unwrap();
    std::os::unix::fs::symlink("../../outside.cur", theme.join("Help.cur")).unwrap();
    std::os::unix::fs::symlink("..", theme.join("loop")).unwrap();
    let packs = Pack::open_folder(&temp.path().join("theme")).unwrap();
    assert_eq!(
        packs[0].pointers.keys().copied().collect::<Vec<_>>(),
        [Role::Arrow, Role::Hand]
    );
}

#[test]
fn packs_can_be_taken_out_put_back_and_mixed_without_losing_their_authors() {
    let temp = tempfile::tempdir().unwrap();
    let library = Library::open(temp.path()).unwrap();
    let bring = |name: &str, author: &str, roles: &[Role]| {
        let info = PackInfo {
            name: name.into(),
            author: Some(author.into()),
            license: Some("MIT".into()),
            ..PackInfo::default()
        };
        let pointers = roles
            .iter()
            .map(|r| (*r, Concept::sample(*r).draw(&[32]).unwrap()))
            .collect();
        library
            .add(&Pack {
                info,
                pointers,
                ..Pack::default()
            })
            .unwrap()
    };
    let (ana, ben) = (
        bring("Ana", "Ana", &[Role::Arrow, Role::Hand]),
        bring("Ben", "Ben", &[Role::Hand, Role::Wait]),
    );
    let mixture = library.mix(&ana, Role::Wait, &ben, "Mi mezcla").unwrap();
    assert_eq!(mixture.files.len(), 3);
    assert_eq!(
        (
            mixture.info.credit(Role::Arrow).pack,
            mixture.info.credit(Role::Wait).author
        ),
        ("Ana".into(), Some("Ben".into()))
    );
    // A mixture of a mixture still says who made each one.
    let again = library
        .mix(&mixture, Role::Hand, &ben, "Mi mezcla")
        .unwrap();
    assert_eq!(again.info.credit(Role::Hand).pack, "Ben");
    assert_eq!(again.info.credit(Role::Arrow).pack, "Ana");
    assert!(library.mix(&ana, Role::Person, &ben, "x").is_err());

    library.remove(&ana).unwrap();
    assert!(!library.list().unwrap().contains(&ana));
    assert!(
        ana.folder.join("Arrow.cur").is_file(),
        "the history may lead back to it"
    );
    library.restore(&ana.folder).unwrap();
    assert!(library.list().unwrap().contains(&ana));
    library.remove(&ana).unwrap();
    assert_eq!(
        bring("Ana", "Ana", &[Role::Arrow, Role::Hand]),
        ana,
        "bringing it again puts it back"
    );
    assert!(library.list().unwrap().contains(&ana));
    let other = tempfile::tempdir().unwrap();
    assert!(Library::open(other.path()).unwrap().remove(&ana).is_err());
}

#[test]
fn the_time_machine_gives_back_exactly_what_there_was() {
    let temp = tempfile::tempdir().unwrap();
    let history = History::open(temp.path().join("historial ñ")).unwrap();
    let mut system = desktop();
    let original = system.state.clone();
    let first = history
        .apply(
            &mut system,
            "Uno",
            State::from([
                ("Arrow".into(), text("a.cur")),
                ("Hand".into(), text("h.cur")),
            ]),
            10,
        )
        .unwrap();
    let second = history
        .apply(
            &mut system,
            "Dos",
            State::from([("Arrow".into(), text("b.cur"))]),
            20,
        )
        .unwrap();
    assert_eq!(
        history
            .list()
            .unwrap()
            .iter()
            .map(|c| c.title.as_str())
            .collect::<Vec<_>>(),
        ["Dos", "Uno"]
    );
    assert!(
        matches!(history.undo(&mut system, first.id), Err(Error::Conflict)),
        "the later one goes first"
    );
    assert_eq!(system.state["Arrow"], text("b.cur"));
    assert_eq!(history.go_before(&mut system, first.id).unwrap(), 2);
    assert_eq!(
        system.state, original,
        "a setting that did not exist does not exist again"
    );
    assert!(matches!(
        history.undo(&mut system, second.id),
        Err(Error::NoChange(_))
    ));
}

#[test]
fn what_somebody_else_changed_is_left_alone() {
    let temp = tempfile::tempdir().unwrap();
    let history = History::open(temp.path()).unwrap();
    let mut system = desktop();
    let change = history
        .apply(
            &mut system,
            "Uno",
            State::from([("Arrow".into(), text("a.cur"))]),
            1,
        )
        .unwrap();
    system.state.insert("Arrow".into(), text("other.cur"));
    assert!(matches!(
        history.undo(&mut system, change.id),
        Err(Error::Conflict)
    ));
    assert_eq!(system.state["Arrow"], text("other.cur"));
}

#[test]
fn a_failure_or_a_dead_program_leaves_no_trace() {
    let temp = tempfile::tempdir().unwrap();
    let history = History::open(temp.path()).unwrap();
    let after = State::from([
        ("Arrow".into(), text("a.cur")),
        ("Hand".into(), text("h.cur")),
    ]);
    let mut system = desktop();
    let original = system.state.clone();
    system.fail_after = Some(1);
    assert!(matches!(
        history.apply(&mut system, "Uno", after.clone(), 1),
        Err(Error::System(_))
    ));
    assert_eq!(system.state, original);

    // It died between two settings: the record is pending and only one was written.
    let done = history.apply(&mut system, "Dos", after, 2).unwrap();
    let file = temp.path().join(format!("{:08}.json", done.id));
    std::fs::write(
        &file,
        std::fs::read_to_string(&file)
            .unwrap()
            .replace("\"applied\"", "\"pending\""),
    )
    .unwrap();
    system
        .write(&State::from([("Hand".into(), Value::Missing)]))
        .unwrap();
    history
        .apply(
            &mut system,
            "Tres",
            State::from([("Wait".into(), text("w.ani"))]),
            3,
        )
        .unwrap();
    assert_eq!(system.state["Arrow"], original["Arrow"]);
    assert_eq!(
        history
            .list()
            .unwrap()
            .iter()
            .find(|c| c.id == done.id)
            .unwrap()
            .phase,
        Phase::Undone
    );
}

#[test]
fn concepts_are_always_the_same_and_check_their_numbers() {
    let concept = Concept::sample(Role::Arrow);
    let drawn = concept.draw(&[32, 48, 64, 96]).unwrap();
    assert_eq!(drawn, concept.draw(&[32, 48, 64, 96]).unwrap());
    assert_eq!(drawn.frames()[0].images()[2].hotspot(), (10, 6));
    let alphas = drawn.frames()[0].images()[0]
        .pixels()
        .iter()
        .skip(3)
        .step_by(4);
    assert!(
        alphas.clone().any(|a| *a == 255)
            && alphas.clone().any(|a| *a == 0)
            && alphas.clone().any(|a| (1..255).contains(a))
    );
    for broken in [
        Concept {
            hotspot: (32.0, 0.0),
            ..concept.clone()
        },
        Concept {
            shadow: f32::NAN,
            ..concept.clone()
        },
        Concept {
            fill: ["#12".into(), "#ñññ".into()],
            ..concept.clone()
        },
    ] {
        assert!(broken.draw(&[32]).is_err());
    }
    assert!(serde_json::from_str::<Concept>(r#"{"role":"Arrow"}"#).is_err());
}

/// Packs of others are not kept in the repository. Set `PUNTEROLA_PACKS` to a folder with some of them unpacked, each one in its own.
#[test]
fn real_packs_can_be_opened_and_kept() {
    let Some(folder) = std::env::var_os("PUNTEROLA_PACKS") else {
        return;
    };
    let temp = tempfile::tempdir().unwrap();
    let library = Library::open(temp.path()).unwrap();
    for path in std::fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().path())
    {
        for pack in Pack::open(&path).unwrap() {
            let moving = pack.pointers.values().filter(|p| p.is_animated()).count();
            println!(
                "{} | {} roles, {moving} animated, {} problems | {:?}",
                pack.info.name,
                pack.pointers.len(),
                pack.problems.len(),
                pack.info.license
            );
            assert!(pack.problems.is_empty(), "{:?}", pack.problems);
            library.add(&pack).unwrap();
        }
    }
    println!("{} kept", library.list().unwrap().len());
}

#[test]
fn the_folder_of_the_first_name_is_still_the_home() {
    let temp = tempfile::tempdir().unwrap();
    let home = || cursor_core::library::home(temp.path());
    assert_eq!(home(), temp.path().join("Punterola"));
    std::fs::create_dir(temp.path().join("Curseta")).unwrap();
    assert_eq!(home(), temp.path().join("Curseta"));
    std::fs::create_dir(temp.path().join("Punterola")).unwrap();
    assert_eq!(home(), temp.path().join("Punterola"));
}
