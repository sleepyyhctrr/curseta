#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! The whole interface without a window. `CURSETA_SHOTS` keeps what is seen, to look at it.

use std::path::Path;

use cursor_core::concept::Concept;
use cursor_core::system::MemorySystem;
use cursor_core::{Role, write};
use cursor_ui::{App, Backdrop, Lang, Message, Page, Surface, art, view};
use iced::{Point, Settings, Size, mouse};
use iced_test::Simulator;

const WIDE: (f32, f32) = (1240.0, 780.0);
const NARROW: (f32, f32) = (900.0, 600.0);

fn look(app: &App, size: (f32, f32)) -> Simulator<'_, Message> {
    let settings = Settings {
        default_font: art::text_font(),
        fonts: art::fonts(),
        ..Settings::default()
    };
    Simulator::with_size(settings, Size::new(size.0, size.1), view(app))
}
fn shot(app: &App, size: (f32, f32), name: &str) {
    if let Some(folder) = std::env::var_os("CURSETA_SHOTS") {
        assert!(
            look(app, size)
                .snapshot(&app.theme())
                .unwrap()
                .matches_image(Path::new(&folder).join(name))
                .unwrap()
        );
    }
}
fn press(app: &mut App, words: &str) {
    let mut ui = look(app, WIDE);
    ui.click(words).unwrap_or_else(|e| panic!("{words}: {e}"));
    let messages: Vec<Message> = ui.into_messages().collect();
    assert!(!messages.is_empty(), "{words} does nothing");
    for m in messages {
        let _ = app.update(m);
    }
}
fn sees(app: &App, words: &str) -> bool {
    look(app, WIDE).find(words).is_ok()
}

fn bring(app: &mut App, root: &Path, from: &Path) {
    let library = cursor_core::library::Library::open(root.join("packs")).unwrap();
    let folders = cursor_core::Pack::open(from)
        .unwrap()
        .iter()
        .map(|p| library.add(p).unwrap().folder)
        .collect();
    let _ = app.update(Message::Brought(Ok(folders)));
}

#[test]
fn from_an_empty_window_to_wearing_a_pack_and_back() {
    let temp = tempfile::tempdir().unwrap();
    let mut app = App::new(
        temp.path(),
        Box::new(MemorySystem::default()),
        true,
        Lang::Es,
    )
    .unwrap();
    assert!(sees(&app, "Trae tu primer pack"));
    shot(&app, WIDE, "empty");

    let from = temp.path().join("Conceptos ñ");
    std::fs::create_dir(&from).unwrap();
    for role in [
        Role::Arrow,
        Role::Hand,
        Role::IBeam,
        Role::Wait,
        Role::SizeAll,
    ] {
        let pointer = Concept::sample(role).draw(&[32, 48, 64, 96]).unwrap();
        std::fs::write(
            from.join(format!(
                "{}.{}",
                role.name(),
                if pointer.is_animated() { "ani" } else { "cur" }
            )),
            write(&pointer).unwrap(),
        )
        .unwrap();
    }
    bring(&mut app, temp.path(), &from);
    assert!(
        sees(&app, "Pack añadido.")
            && sees(&app, "5 de 17 · 1 animado")
            && sees(&app, "12 seguirán siendo los de Windows.")
    );
    let _ = app.update(Message::Hotspot(true));
    shot(&app, WIDE, "pack");

    press(&mut app, "Usar este pack");
    assert!(sees(&app, "Ahora llevas Conceptos ñ") && !sees(&app, "Usar este pack"));
    press(&mut app, "Historial");
    assert!(sees(&app, "Volver a antes de esto"));
    shot(&app, WIDE, "history");
    press(&mut app, "Volver a antes de esto");
    assert!(sees(&app, "Los cursores vuelven a estar como antes."));
    assert!(look(&app, WIDE).find("Volver a antes de esto").is_err());

    press(&mut app, "Ajustes");
    press(&mut app, "English");
    press(&mut app, "Where to get them");
    assert!(sees(&app, "Bibata"));
    shot(&app, WIDE, "catalogue");
    press(&mut app, "Concepts");
    let _ = app.update(Message::ConceptRole(Role::Hand));
    let _ = app.update(Message::Side(96));
    shot(&app, WIDE, "concept");
    shot(&app, NARROW, "concept-narrow");

    // Saving never writes over what there was.
    let out = tempfile::tempdir().unwrap();
    for _ in 0..2 {
        let _ = app.update(Message::ConceptSaveIn(Some(out.path().into())));
    }
    assert!(out.path().join("Hand.cur").is_file() && out.path().join("Hand 2.cur").is_file());
}

#[test]
fn a_problem_is_told_in_plain_words() {
    let temp = tempfile::tempdir().unwrap();
    let mut app = App::new(
        temp.path(),
        Box::new(MemorySystem::default()),
        false,
        Lang::Es,
    )
    .unwrap();
    let _ = app.update(Message::Brought(Err(
        Lang::Es.error(&cursor_core::Error::Pack("x".into()))
    )));
    assert!(sees(
        &app,
        "No he encontrado cursores ahí. Prueba con el .zip o .tar que se descarga, o con su carpeta."
    ));
    press(&mut app, "\u{E711}");
    assert!(sees(&app, "Trae tu primer pack"));
}

/// The hand goes over the places of the rehearsal, and each one asks for its pointer.
#[test]
fn the_pointers_can_be_tried_without_touching_windows() {
    let temp = tempfile::tempdir().unwrap();
    let from = temp.path().join("Prueba");
    std::fs::create_dir(&from).unwrap();
    for role in [Role::Arrow, Role::Hand, Role::IBeam] {
        std::fs::write(
            from.join(format!("{}.cur", role.name())),
            write(&Concept::sample(role).draw(&[48]).unwrap()).unwrap(),
        )
        .unwrap();
    }
    let mut app = App::new(
        temp.path(),
        Box::new(MemorySystem::default()),
        true,
        Lang::Es,
    )
    .unwrap();
    bring(&mut app, temp.path(), &from);
    let _ = app.update(Message::Quiet);
    let _ = app.update(Message::Select(0));
    press(&mut app, "Probarlos");
    let place = {
        let mut ui = look(&app, WIDE);
        let link = ui.find("Esto es un enlace").unwrap();
        link.visible_bounds().unwrap().center()
    };
    let mut ui = look(&app, WIDE);
    ui.point_at(place);
    ui.simulate([iced::Event::Mouse(mouse::Event::CursorMoved {
        position: place,
    })]);
    let said: Vec<Message> = ui.into_messages().collect();
    assert!(
        said.iter().any(|m| matches!(m, Message::Zone(Role::Hand))),
        "{said:?}"
    );
    assert!(
        said.iter()
            .any(|m| matches!(m, Message::Moved(Some(Point { .. })))),
        "{said:?}"
    );
    for m in said {
        let _ = app.update(m);
    }
    shot(&app, WIDE, "try");
}

#[test]
fn the_theme_and_the_language_are_remembered() {
    let temp = tempfile::tempdir().unwrap();
    let open = || {
        App::new(
            temp.path(),
            Box::new(MemorySystem::default()),
            true,
            Lang::Es,
        )
        .unwrap()
    };
    let mut app = open();
    press(&mut app, "Ajustes");
    for surface in Surface::ALL {
        let _ = app.update(Message::Theme(surface));
        shot(&app, WIDE, &format!("theme-{surface:?}"));
    }
    press(&mut app, "Arena Nirela");
    press(&mut app, "English");
    let app = open();
    assert!(sees(&app, "Bring your first pack"));
    assert_eq!(app.theme().palette().text, iced::color!(0x241F18));
}

/// With packs of others, which are not in the repository.
#[test]
fn real_packs_fit_in_the_window() {
    let Some(folder) = std::env::var_os("CURSETA_PACKS") else {
        return;
    };
    let temp = tempfile::tempdir().unwrap();
    let mut app = App::new(
        temp.path(),
        Box::new(MemorySystem::default()),
        true,
        Lang::Es,
    )
    .unwrap();
    for path in std::fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().path())
    {
        bring(&mut app, temp.path(), &path);
    }
    let _ = app.update(Message::Quiet);
    let _ = app.update(Message::Select(3));
    shot(&app, WIDE, "library");
    shot(&app, NARROW, "library-narrow");
    let _ = app.update(Message::Theme(Surface::Sand));
    shot(&app, WIDE, "library-sand");
    let _ = app.update(Message::Theme(Surface::Carbon));
    let _ = app.update(Message::Go(Page::Pack));
    shot(&app, WIDE, "real");
    let _ = app.update(Message::Quiet);
    let _ = app.update(Message::Backdrop(Backdrop::Checker));
    let _ = app.update(Message::Hotspot(true));
    let _ = app.update(Message::Side(64));
    shot(&app, NARROW, "real-narrow");
}
