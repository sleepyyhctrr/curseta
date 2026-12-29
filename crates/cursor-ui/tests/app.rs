#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! The whole interface without a window. `PUNTEROLA_SHOTS` keeps what is seen, to look at it.

use std::path::Path;

use cursor_core::catalogue::Style;
use cursor_core::concept::Concept;
use cursor_core::system::MemorySystem;
use cursor_core::{Pack, PackInfo, Role, write};
use cursor_ui::{Accent, App, Backdrop, Lang, Message, Page, Surface, art, view};
use iced::keyboard::{Key, Modifiers, key::Named};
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
fn shot(app: &mut App, size: (f32, f32), name: &str) {
    // The window tells its width, and here there is no window.
    let _ = app.update(Message::Wide(size.0));
    if let Some(folder) = std::env::var_os("PUNTEROLA_SHOTS") {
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
fn keep(app: &mut App, name: &str) {
    shot(app, WIDE, name);
    shot(app, NARROW, &format!("{name}-narrow"));
    let _ = app.update(Message::Wide(WIDE.0));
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
    keep(&mut app, "empty");
    let _ = app.update(Message::Hover(true));
    assert!(sees(&app, "Suéltalo donde quieras"));
    keep(&mut app, "drop");
    let _ = app.update(Message::Hover(false));
    press(&mut app, "Historial");
    assert!(sees(&app, "Aquí no ha pasado nada"));
    shot(&mut app, WIDE, "history-empty");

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
    assert!(!sees(&app, "Editar datos"));
    assert!(
        sees(&app, "Pack añadido.")
            && sees(
                &app,
                "5 cursores, 1 animado. Los otros 12 seguirán siendo los de Windows."
            )
    );
    let _ = app.update(Message::Hotspot(true));
    shot(&mut app, WIDE, "pack");

    press(&mut app, "Usar este pack");
    assert!(sees(&app, "Ahora llevas Conceptos ñ") && !sees(&app, "Usar este pack"));
    assert!(sees(&app, "Volver a los de antes"));
    press(&mut app, "Historial");
    assert!(sees(&app, "Volver a antes de esto"));
    shot(&mut app, WIDE, "history");
    press(&mut app, "Volver a antes de esto");
    assert!(sees(&app, "Los cursores vuelven a estar como antes."));
    assert!(look(&app, WIDE).find("Volver a antes de esto").is_err());

    press(&mut app, "Ajustes");
    press(&mut app, "English");
    press(&mut app, "Discover");
    assert!(sees(&app, "Bibata"));
    assert!(sees(&app, "Inspired by KDE Breeze."));
    keep(&mut app, "catalogue");
    press(&mut app, "Settings");
    press(&mut app, "Concepts");
    let _ = app.update(Message::ConceptRole(Role::Hand));
    let _ = app.update(Message::Side(96));
    shot(&mut app, WIDE, "concept");
    shot(&mut app, NARROW, "concept-narrow");

    // Saving never writes over what there was.
    let out = tempfile::tempdir().unwrap();
    for _ in 0..2 {
        let _ = app.update(Message::ConceptSaveIn(Some(out.path().into())));
    }
    assert!(out.path().join("Hand.cur").is_file() && out.path().join("Hand 2.cur").is_file());
}

#[test]
fn concept_details_can_be_edited_and_undone_in_the_inspector() {
    for (lang, tongue) in [(Lang::Es, "es"), (Lang::En, "en")] {
        for (surface, tone) in [(Surface::Alabaster, "light"), (Surface::Carbon, "dark")] {
            let temp = tempfile::tempdir().unwrap();
            let mut app =
                App::new(temp.path(), Box::new(MemorySystem::default()), true, lang).unwrap();
            let _ = app.update(Message::Theme(surface));
            let _ = app.update(Message::Go(Page::Settings));
            #[cfg(windows)]
            assert!(sees(
                &app,
                lang.t(
                    "Puntero del mouse en Accesibilidad",
                    "Mouse pointer accessibility settings"
                )
            ));
            shot(&mut app, WIDE, &format!("pointer-settings-{tongue}-{tone}"));
            press(&mut app, lang.t("Conceptos", "Concepts"));
            press(
                &mut app,
                lang.t("Guardar en la biblioteca", "Save to library"),
            );
            let library = cursor_core::library::Library::open(temp.path().join("packs")).unwrap();
            let original = library.list().unwrap().remove(0);
            press(&mut app, lang.t("Usar este pack", "Use this pack"));
            press(&mut app, lang.t("Editar datos", "Edit details"));
            for (field, value) in ["Luna", "Nirela", "MIT"].into_iter().enumerate() {
                let _ = app.update(Message::DetailsInput(field, value.into()));
            }
            shot(&mut app, WIDE, &format!("pack-details-{tongue}-{tone}"));
            press(&mut app, lang.t("Guardar", "Save"));
            assert!(sees(&app, "Nirela · MIT"));
            assert!(sees(&app, lang.t("Lo llevas puesto", "You are wearing it")));
            press(&mut app, lang.t("Deshacer", "Undo"));
            assert_eq!(library.list().unwrap(), [original]);
        }
    }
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
    shot(&mut app, WIDE, "try");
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
        keep(&mut app, &format!("theme-{surface:?}"));
    }
    press(&mut app, "Arena Nirela");
    press(&mut app, "English");
    let app = open();
    assert!(sees(&app, "Bring your first pack"));
    assert_eq!(app.theme().palette().text, iced::color!(0x241F18));
}

/// Our own concepts in six colours, each one a whole pack.
fn colours(app: &mut App, root: &Path, lang: Lang) {
    let packs = [
        ("Cian", "Teal", "#8AF5E6", "#12A594"),
        ("Ámbar", "Amber", "#FFD9A0", "#F08C1E"),
        ("Hielo", "Ice", "#C3E4FF", "#3E9BE8"),
        ("Coral", "Coral", "#FFB9B9", "#E8505B"),
        ("Violeta", "Violet", "#DCCBFF", "#7E57E0"),
        ("Nieve", "Snow", "#FFFFFF", "#C9CDD6"),
    ];
    let library = cursor_core::library::Library::open(root.join("packs")).unwrap();
    for (es, en, top, bottom) in packs {
        let pointers = Role::ALL.into_iter().map(|role| {
            let concept = Concept {
                fill: [top.into(), bottom.into()],
                ..Concept::sample(role)
            };
            (role, concept.draw(&[32, 48, 96]).unwrap())
        });
        let info = PackInfo {
            name: format!("{} {}", lang.t("Concepto", "Concept"), lang.t(es, en)),
            author: Some("Nirela".into()),
            license: Some("MIT".into()),
            ..PackInfo::default()
        };
        library
            .add(&Pack {
                info,
                pointers: pointers.collect(),
                ..Pack::default()
            })
            .unwrap();
    }
    let _ = app.update(Message::Brought(Ok(Vec::new())));
    let _ = app.update(Message::Quiet);
}
fn keys(app: &mut App, all: &[Named]) {
    for named in all {
        let message = cursor_ui::press(&Key::Named(*named), Modifiers::empty()).unwrap();
        let _ = app.update(message);
    }
}

#[test]
fn packs_are_searched_mixed_and_taken_out_and_everything_can_be_taken_back() {
    let temp = tempfile::tempdir().unwrap();
    let mut app = App::new(
        temp.path(),
        Box::new(MemorySystem::default()),
        true,
        Lang::Es,
    )
    .unwrap();
    colours(&mut app, temp.path(), Lang::Es);
    let _ = app.update(Message::Search("coral".into()));
    assert!(sees(&app, "Concepto Coral") && look(&app, WIDE).find("Concepto Hielo").is_err());
    let _ = app.update(Message::Search("nadie".into()));
    assert!(sees(&app, "Ningún pack se llama así"));
    keep(&mut app, "nothing");
    let _ = app.update(Message::Escape);

    // By name: Ámbar, Cian, Coral.
    let _ = app.update(Message::Select(2));
    keys(&mut app, &[Named::Enter]);
    press(&mut app, "Enlace");
    assert!(sees(
        &app,
        "Cambiarlo por el de otro pack. El original no se toca."
    ));
    shot(&mut app, WIDE, "mix-choose");
    press(&mut app, "Concepto Violeta");
    assert!(sees(&app, "Enlace de Concepto Violeta en tu mezcla."));
    let _ = app.update(Message::Quiet);
    keys(&mut app, &[Named::ArrowLeft]);
    press(&mut app, "Concepto Hielo");
    let _ = app.update(Message::Escape);
    keys(&mut app, &[Named::Escape]);
    assert!(
        sees(&app, "Mezcla tuya") && sees(&app, "Con cursores de") && sees(&app, "Nirela · MIT")
    );
    shot(&mut app, WIDE, "mix");

    press(&mut app, "\u{E74D}");
    assert!(sees(&app, "Has quitado Mi mezcla") && look(&app, WIDE).find("Mezcla tuya").is_err());
    press(&mut app, "Deshacer");
    assert!(sees(&app, "Mezcla tuya"));

    // The one in use cannot be taken out, not even with a message.
    press(&mut app, "Usar este pack");
    let _ = app.update(Message::Remove);
    assert!(sees(&app, "Mezcla tuya"));
    press(&mut app, "Deshacer");
    assert!(sees(&app, "Usar este pack"));
}

#[test]
fn a_stale_window_cannot_remove_a_pack_applied_in_another_window() {
    use cursor_core::system::{PointerSystem, State};
    use std::{cell::RefCell, rc::Rc};

    #[derive(Clone, Default)]
    struct Desktop(Rc<RefCell<MemorySystem>>);

    impl PointerSystem for Desktop {
        fn read(&self, names: &[&str]) -> cursor_core::Result<State> {
            self.0.borrow().read(names)
        }

        fn write(&mut self, state: &State) -> cursor_core::Result<()> {
            self.0.borrow_mut().write(state)
        }

        fn announce(&mut self) -> cursor_core::Result<()> {
            self.0.borrow_mut().announce()
        }
    }

    let dir = tempfile::tempdir().unwrap();
    let desktop = Desktop::default();
    let mut first = App::new(dir.path(), Box::new(desktop.clone()), true, Lang::En).unwrap();
    colours(&mut first, dir.path(), Lang::En);
    let mut stale = App::new(dir.path(), Box::new(desktop), true, Lang::En).unwrap();
    for app in [&mut first, &mut stale] {
        let _ = app.update(Message::Select(0));
        let _ = app.update(Message::Go(Page::Pack));
    }
    let _ = first.update(Message::Wear);
    let _ = stale.update(Message::Remove);
    assert!(sees(&stale, "This pack is in use."));
    let library = cursor_core::library::Library::open(dir.path().join("packs")).unwrap();
    assert_eq!(library.list().unwrap().len(), 6);
}

#[test]
fn undoing_a_mixture_gives_back_the_one_that_there_was() {
    let temp = tempfile::tempdir().unwrap();
    let mut app = App::new(
        temp.path(),
        Box::new(MemorySystem::default()),
        true,
        Lang::Es,
    )
    .unwrap();
    colours(&mut app, temp.path(), Lang::Es);
    let count = |root: &Path| {
        cursor_core::library::Library::open(root.join("packs"))
            .unwrap()
            .list()
            .unwrap()
    };
    let _ = app.update(Message::Select(1));
    let _ = app.update(Message::Go(Page::Pack));
    press(&mut app, "Enlace");
    press(&mut app, "Concepto Hielo");
    let first = count(temp.path());
    assert_eq!(first.len(), 7);
    press(&mut app, "Concepto Violeta");
    assert_eq!(
        count(temp.path()).len(),
        7,
        "a mixture that changes is still one"
    );
    press(&mut app, "Deshacer");
    assert_eq!(count(temp.path()), first);
}

/// The pictures of the website and of the README, only with our own drawings.
#[test]
fn pictures_for_the_web() {
    for (lang, code) in [(Lang::Es, "es"), (Lang::En, "en")] {
        let temp = tempfile::tempdir().unwrap();
        let mut app = App::new(temp.path(), Box::new(MemorySystem::default()), true, lang).unwrap();
        colours(&mut app, temp.path(), lang);
        for (surface, suffix) in [(Surface::Carbon, ""), (Surface::Alabaster, "-light")] {
            let code = format!("{code}{suffix}");
            let _ = app.update(Message::Theme(surface));
            let _ = app.update(Message::Select(0));
            let _ = app.update(Message::Go(Page::Library));
            shot(&mut app, WIDE, &format!("web-library-{code}"));
            shot(&mut app, NARROW, &format!("web-narrow-{code}"));
            let _ = app.update(Message::Wide(WIDE.0));
            let _ = app.update(Message::Go(Page::Pack));
            let _ = app.update(Message::Trying(false));
            let _ = app.update(Message::Side(48));
            shot(&mut app, WIDE, &format!("web-pack-{code}"));
            press(&mut app, lang.t("Probarlos", "Try them"));
            let _ = app.update(Message::Side(64));
            let _ = app.update(Message::Zone(Role::Hand));
            let _ = app.update(Message::Moved(Some(Point::new(90.0, 96.0))));
            shot(&mut app, WIDE, &format!("web-try-{code}"));
            let _ = app.update(Message::Go(Page::Catalogue));
            shot(&mut app, WIDE, &format!("web-discover-{code}"));
            let _ = app.update(Message::Go(Page::Settings));
            assert!(sees(
                &app,
                lang.t("Copiar licencias de Rust", "Copy Rust licences")
            ));
            shot(&mut app, WIDE, &format!("settings-{code}"));
        }
    }
}

/// External packs are rendered in memory so their artwork stays out of screenshots.
#[test]
fn real_packs_fit_in_the_window() {
    let Some(folder) = std::env::var_os("PUNTEROLA_PACKS") else {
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
    let render = |app: &mut App| {
        for size in [WIDE, NARROW] {
            let _ = app.update(Message::Wide(size.0));
            let _ = look(app, size).snapshot(&app.theme()).unwrap();
        }
        let _ = app.update(Message::Wide(WIDE.0));
    };
    let _ = app.update(Message::Quiet);
    let _ = app.update(Message::Select(3));
    render(&mut app);
    let _ = app.update(Message::Theme(Surface::Sand));
    render(&mut app);
    let _ = app.update(Message::Go(Page::Pack));
    let _ = app.update(Message::Language(Lang::En));
    let _ = app.update(Message::Accent(Accent::Violet));
    render(&mut app);
    let _ = app.update(Message::Theme(Surface::Carbon));
    let _ = app.update(Message::Language(Lang::Es));
    let _ = app.update(Message::Role(Some(Role::Hand)));
    let _ = app.update(Message::Backdrop(Backdrop::Checker));
    let _ = app.update(Message::Hotspot(true));
    let _ = app.update(Message::Side(64));
    render(&mut app);
    let _ = app.update(Message::Wear);
    let _ = app.update(Message::Go(Page::Library));
    render(&mut app);
    let _ = app.update(Message::Accent(Accent::Coral));
    let _ = app.update(Message::Fold);
    render(&mut app);
}

fn fresh(root: &Path) -> App {
    App::new(root, Box::new(MemorySystem::default()), true, Lang::Es).unwrap()
}

#[test]
fn the_accent_and_the_folded_bar_are_remembered() {
    let temp = tempfile::tempdir().unwrap();
    let mut app = fresh(temp.path());
    for accent in Accent::ALL {
        let _ = app.update(Message::Accent(accent));
        assert_eq!(app.theme().palette().primary, accent.colour(true));
    }
    assert!(sees(&app, "Mis packs"));
    let fold = cursor_ui::press(&Key::Character("b".into()), Modifiers::COMMAND).unwrap();
    let _ = app.update(fold);
    assert!(!sees(&app, "Mis packs"));
    let mut app = fresh(temp.path());
    assert!(!sees(&app, "Mis packs"));
    assert_eq!(app.theme().palette().primary, Accent::Red.colour(true));
    let _ = app.update(Message::Fold);
    assert!(sees(&app, "Mis packs"));

    // In a narrow window it folds alone. Unfolding it there is only for now.
    let _ = app.update(Message::Wide(NARROW.0));
    assert!(!sees(&app, "Mis packs"));
    let _ = app.update(Message::Fold);
    assert!(sees(&app, "Mis packs"));
    let _ = app.update(Message::Wide(WIDE.0));
    assert!(sees(&app, "Mis packs"));
    let _ = app.update(Message::Wide(NARROW.0));
    assert!(!sees(&app, "Mis packs"));
}

#[test]
fn settings_of_an_older_version_are_still_read() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::write(
        temp.path().join("settings.json"),
        r#"{"lang":"En","surface":"Forest"}"#,
    )
    .unwrap();
    let app = fresh(temp.path());
    assert!(sees(&app, "My packs"));
    assert_eq!(app.theme().palette().primary, Accent::Cyan.colour(true));
}

#[test]
fn the_theme_of_the_system_follows_its_light() {
    let temp = tempfile::tempdir().unwrap();
    let mut app = fresh(temp.path());
    let _ = app.update(Message::Theme(Surface::System));
    let _ = app.update(Message::Daylight(true));
    assert_eq!(app.theme().palette().text, iced::color!(0x19191D));
    assert_eq!(app.theme().palette().primary, Accent::Cyan.colour(false));
    let _ = app.update(Message::Daylight(false));
    assert_eq!(app.theme().palette().text, iced::color!(0xF6F6F8));
    // The others do not listen.
    let _ = app.update(Message::Theme(Surface::Forest));
    let before = app.theme().palette().text;
    let _ = app.update(Message::Daylight(true));
    assert_eq!(app.theme().palette().text, before);
}

#[test]
fn the_catalogue_is_searched_and_filtered() {
    let all = cursor_core::catalogue::all().unwrap();
    let temp = tempfile::tempdir().unwrap();
    let mut app = fresh(temp.path());
    press(&mut app, "Descubrir");
    let count = |app: &App, n: usize| assert!(sees(app, &n.to_string()), "{n}");
    count(&app, all.len());
    let _ = app.update(Message::Ready(true));
    count(&app, all.iter().filter(|k| k.windows).count());
    press(&mut app, "Sencillos");
    let left = all
        .iter()
        .filter(|k| k.windows && k.style == Style::Minimal)
        .count();
    count(&app, left);
    let _ = app.update(Message::Ready(false));
    press(&mut app, "Todos");
    let _ = app.update(Message::Wanted("SCHAFF".into()));
    assert!(sees(&app, "Phinger Cursors") && !sees(&app, "Bibata"));
    let _ = app.update(Message::Wanted("nadie".into()));
    assert!(sees(&app, "Nada por aquí"));
    let _ = app.update(Message::Escape);
    count(&app, all.len());
    let _ = app.update(Message::Theme(Surface::Alabaster));
    keep(&mut app, "catalogue-light");
}

/// Only one pointer moves at a time, and only if somebody looks at it.
#[test]
fn nothing_moves_until_it_is_pointed_at() {
    let temp = tempfile::tempdir().unwrap();
    let mut app = fresh(temp.path());
    colours(&mut app, temp.path(), Lang::Es);
    let _ = app.update(Message::Select(0));
    let _ = app.update(Message::Go(Page::Pack));
    assert_eq!(app.animating(), None);
    let _ = app.update(Message::Over(Role::Arrow, true));
    assert_eq!(app.animating(), None, "it is not animated");
    // The new one speaks before the old one.
    let _ = app.update(Message::Over(Role::Wait, true));
    let _ = app.update(Message::Over(Role::Arrow, false));
    assert_eq!(app.animating(), Some(Role::Wait));
    let _ = app.update(Message::Front(false));
    assert_eq!(app.animating(), None);
    let _ = app.update(Message::Front(true));
    let _ = app.update(Message::Over(Role::Wait, false));
    assert_eq!(app.animating(), None);
    // Trying them, the one under the hand.
    let _ = app.update(Message::Trying(true));
    let _ = app.update(Message::Zone(Role::Wait));
    assert_eq!(app.animating(), None);
    let _ = app.update(Message::Moved(Some(Point::new(9.0, 9.0))));
    assert!(app.animating().is_some());
    let _ = app.update(Message::Left(Role::Wait));
    assert_eq!(app.animating(), None);
}

/// Iced draws the whole window again only when its background changes, and the eye must not notice.
#[test]
fn words_that_change_get_a_clean_window() {
    let temp = tempfile::tempdir().unwrap();
    let mut app = App::new(
        temp.path(),
        Box::new(MemorySystem::default()),
        true,
        Lang::Es,
    )
    .unwrap();
    let back = |app: &App| app.theme().palette().background;
    let before = back(&app);
    let _ = app.update(Message::Moved(Some(Point::new(1.0, 1.0))));
    assert_eq!(back(&app), before, "a picture that moves is drawn alone");
    let _ = app.update(Message::Go(Page::Settings));
    assert_ne!(back(&app), before);
    assert_eq!(back(&app).into_rgba8(), before.into_rgba8());
}
