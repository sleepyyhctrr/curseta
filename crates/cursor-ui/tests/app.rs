#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! The whole interface without a window. `PUNTEROLA_SHOTS` keeps what is seen, to look at it.

use std::path::Path;

use cursor_core::catalogue::Style;
use cursor_core::concept::Concept;
use cursor_core::system::{MemorySystem, PointerSystem, State, Value};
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
use cursor_core::history::{History, Phase};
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
                "5 cursores, 1 animado. Los otros 12 serán los del sistema."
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
    assert!(sees(&app, "Mueve la mano por aquí. Aún no se cambia nada."));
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

// --- Included collection helpers (pure Rust, using our own Concept drawings) ---

fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & (0u32.wrapping_sub(crc & 1)));
        }
    }
    !crc
}

fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a_2f98,
        0x7137_4491,
        0xb5c0_fbcf,
        0xe9b5_dba5,
        0x3956_c25b,
        0x59f1_11f1,
        0x923f_82a4,
        0xab1c_5ed5,
        0xd807_aa98,
        0x1283_5b01,
        0x2431_85be,
        0x550c_7dc3,
        0x72be_5d74,
        0x80de_b1fe,
        0x9bdc_06a7,
        0xc19b_f174,
        0xe49b_69c1,
        0xefbe_4786,
        0x0fc1_9dc6,
        0x240c_a1cc,
        0x2de9_2c6f,
        0x4a74_84aa,
        0x5cb0_a9dc,
        0x76f9_88da,
        0x983e_5152,
        0xa831_c66d,
        0xb003_27c8,
        0xbf59_7fc7,
        0xc6e0_0bf3,
        0xd5a7_9147,
        0x06ca_6351,
        0x1429_2967,
        0x27b7_0a85,
        0x2e1b_2138,
        0x4d2c_6dfc,
        0x5338_0d13,
        0x650a_7354,
        0x766a_0abb,
        0x81c2_c92e,
        0x9272_2c85,
        0xa2bf_e8a1,
        0xa81a_664b,
        0xc24b_8b70,
        0xc76c_51a3,
        0xd192_e819,
        0xd699_0624,
        0xf40e_3585,
        0x106a_a070,
        0x19a4_c116,
        0x1e37_6c08,
        0x2748_774c,
        0x34b0_bcb5,
        0x391c_0cb3,
        0x4ed8_aa4a,
        0x5b9c_ca4f,
        0x682e_6ff3,
        0x748f_82ee,
        0x78a5_636f,
        0x84c8_7814,
        0x8cc7_0208,
        0x90be_fffa,
        0xa450_6ceb,
        0xbef9_a3f7,
        0xc671_78f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];
    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (slot, delta) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(delta);
        }
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
}

fn vlq(mut n: u64, out: &mut Vec<u8>) {
    loop {
        let mut b = (n & 0x7F) as u8;
        n >>= 7;
        if n != 0 {
            b |= 0x80;
        }
        out.push(b);
        if n == 0 {
            break;
        }
    }
}

fn xz_uncompressed(data: &[u8]) -> Vec<u8> {
    let flags = [0x00u8, 0x01u8]; // CRC32
    let mut out = Vec::new();
    // Stream Header
    out.extend_from_slice(b"\xFD7zXZ\x00");
    out.extend_from_slice(&flags);
    out.extend_from_slice(&crc32(&flags).to_le_bytes());

    // Block Header (12 bytes total: size=2 => (2+1)*4 = 12)
    let block_head = [2u8, 0x00, 0x21, 0x01, 0x00, 0x00, 0x00, 0x00];
    out.extend_from_slice(&block_head);
    out.extend_from_slice(&crc32(&block_head).to_le_bytes());

    // Compressed Data: LZMA2 uncompressed chunks
    let mut comp = Vec::new();
    for (i, chunk) in data.chunks(65_536).enumerate() {
        comp.push(if i == 0 { 0x01 } else { 0x02 });
        comp.extend_from_slice(&((chunk.len() - 1) as u16).to_be_bytes());
        comp.extend_from_slice(chunk);
    }
    comp.push(0x00);
    let unpadded = (block_head.len() + 4 + comp.len() + 4) as u64;
    let pad = (4 - (comp.len() % 4)) % 4;
    out.extend_from_slice(&comp);
    out.resize(out.len() + pad, 0);
    out.extend_from_slice(&crc32(data).to_le_bytes());

    // Index
    let mut idx = vec![0x00u8, 0x01u8];
    vlq(unpadded, &mut idx);
    vlq(data.len() as u64, &mut idx);
    while idx.len() % 4 != 0 {
        idx.push(0);
    }
    let idx_crc = crc32(&idx);
    idx.extend_from_slice(&idx_crc.to_le_bytes());
    out.extend_from_slice(&idx);

    // Stream Footer
    let backward = ((idx.len() / 4) - 1) as u32;
    let mut foot_body = Vec::with_capacity(6);
    foot_body.extend_from_slice(&backward.to_le_bytes());
    foot_body.extend_from_slice(&flags);
    out.extend_from_slice(&crc32(&foot_body).to_le_bytes());
    out.extend_from_slice(&foot_body);
    out.extend_from_slice(b"YZ");
    out
}

fn tar_bytes(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (name, data) in files {
        let mut head = [0u8; 512];
        let nb = name.as_bytes();
        head[..nb.len()].copy_from_slice(nb);
        head[100..108].copy_from_slice(b"0000644\0");
        head[108..116].copy_from_slice(b"0000000\0");
        head[116..124].copy_from_slice(b"0000000\0");
        let size = format!("{:011o}\0", data.len());
        head[124..136].copy_from_slice(size.as_bytes());
        head[136..148].copy_from_slice(b"00000000000\0");
        head[148..156].copy_from_slice(b"        ");
        head[156] = b'0';
        head[257..263].copy_from_slice(b"ustar\0");
        head[263..265].copy_from_slice(b"00");
        let sum: u32 = head.iter().map(|&b| u32::from(b)).sum();
        let sum_str = format!("{sum:06o}\0 ");
        head[148..156].copy_from_slice(sum_str.as_bytes());
        out.extend_from_slice(&head);
        out.extend_from_slice(data);
        let rem = data.len() % 512;
        if rem != 0 {
            out.resize(out.len() + (512 - rem), 0);
        }
    }
    out.resize(out.len() + 1024, 0);
    out
}

fn faces_png(top: &str, bottom: &str, border: &str) -> Vec<u8> {
    use cursor_core::collection::{FACE, FACES};
    let width = FACE * FACES.len() as u32;
    let height = FACE;
    let mut rgba = vec![0u8; (width * height * 4) as usize];
    for (slot, &role) in FACES.iter().enumerate() {
        let concept = Concept {
            fill: [top.into(), bottom.into()],
            border: border.into(),
            ..Concept::sample(role)
        };
        let ptr = concept.draw(&[FACE]).unwrap();
        let img = ptr.frames()[0].best(FACE).unwrap();
        for y in 0..FACE {
            for x in 0..FACE {
                let src = ((y * FACE + x) * 4) as usize;
                let dst = ((y * width + slot as u32 * FACE + x) * 4) as usize;
                rgba[dst..dst + 4].copy_from_slice(&img.pixels()[src..src + 4]);
            }
        }
    }
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, width, height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&rgba).unwrap();
    out
}

struct SampleSpec<'a> {
    id: &'a str,
    family: &'a str,
    variant: &'a str,
    author: &'a str,
    license: &'a str,
    page: &'a str,
    style: Style,
    swatch: &'a str,
    top: &'a str,
    bottom: &'a str,
    border: &'a str,
}

fn build_collection(root: &Path) -> cursor_core::collection::Collection {
    use cursor_core::collection::Included;
    std::fs::create_dir_all(root).unwrap();
    let specs = [
        SampleSpec {
            id: "brisa-cian",
            family: "Brisa",
            variant: "Cian",
            author: "Nirela",
            license: "MIT",
            page: "https://github.com/ful1e5/Bibata_Cursor",
            style: Style::Minimal,
            swatch: "#2AD9C5",
            top: "#8AF5E6",
            bottom: "#12A594",
            border: "#1D1A27",
        },
        SampleSpec {
            id: "brisa-ambar",
            family: "Brisa",
            variant: "Ámbar",
            author: "Nirela",
            license: "MIT",
            page: "https://github.com/ful1e5/Bibata_Cursor",
            style: Style::Minimal,
            swatch: "#F08C1E",
            top: "#FFD9A0",
            bottom: "#F08C1E",
            border: "#1D1A27",
        },
        SampleSpec {
            id: "brisa-obsidiana",
            family: "Brisa",
            variant: "Obsidiana",
            author: "Nirela",
            license: "MIT",
            page: "https://github.com/ful1e5/Bibata_Cursor",
            style: Style::Minimal,
            swatch: "#23252C",
            top: "#4E5260",
            bottom: "#1A1B20",
            border: "#F4F4F6",
        },
        SampleSpec {
            id: "albor-nieve",
            family: "Albor",
            variant: "Nieve",
            author: "Nirela",
            license: "CC-BY-SA-4.0",
            page: "https://example.invalid/albor",
            style: Style::Classic,
            swatch: "#F2F4F8",
            top: "#FFFFFF",
            bottom: "#C9CDD6",
            border: "#1D1A27",
        },
        SampleSpec {
            id: "albor-grafito",
            family: "Albor",
            variant: "Grafito",
            author: "Nirela",
            license: "CC-BY-SA-4.0",
            page: "https://example.invalid/albor",
            style: Style::Classic,
            swatch: "#4B505C",
            top: "#6A7080",
            bottom: "#2B2E36",
            border: "#F5F5F7",
        },
        SampleSpec {
            id: "prisma-coral",
            family: "Prisma",
            variant: "Coral",
            author: "Nirela",
            license: "GPL-3.0",
            page: "https://example.invalid/prisma",
            style: Style::Colourful,
            swatch: "#E8505B",
            top: "#FFB9B9",
            bottom: "#E8505B",
            border: "#1D1A27",
        },
        SampleSpec {
            id: "prisma-violeta",
            family: "Prisma",
            variant: "Violeta",
            author: "Nirela",
            license: "GPL-3.0",
            page: "https://example.invalid/prisma",
            style: Style::Colourful,
            swatch: "#7E57E0",
            top: "#DCCBFF",
            bottom: "#7E57E0",
            border: "#1D1A27",
        },
        SampleSpec {
            id: "prisma-hielo",
            family: "Prisma",
            variant: "Hielo",
            author: "Nirela",
            license: "GPL-3.0",
            page: "https://example.invalid/prisma",
            style: Style::Colourful,
            swatch: "#3E9BE8",
            top: "#C3E4FF",
            bottom: "#3E9BE8",
            border: "#1D1A27",
        },
        SampleSpec {
            id: "trazo-bosque",
            family: "Trazo",
            variant: "",
            author: "Nirela",
            license: "MIT",
            page: "https://example.invalid/trazo",
            style: Style::Playful,
            swatch: "#39A97C",
            top: "#97F0CA",
            bottom: "#228B62",
            border: "#14241D",
        },
    ];
    let mut packs = Vec::new();
    for s in specs {
        let mut entries = Vec::new();
        for role in Role::ALL {
            let concept = Concept {
                fill: [s.top.into(), s.bottom.into()],
                border: s.border.into(),
                ..Concept::sample(role)
            };
            let ptr = concept.draw(&[32, 48, 64]).unwrap();
            let ext = if ptr.is_animated() { "ani" } else { "cur" };
            entries.push((
                format!("{}/{}.{}", s.id, role.name(), ext),
                write(&ptr).unwrap(),
            ));
        }
        let archive = xz_uncompressed(&tar_bytes(&entries));
        let sha256 = sha256_hex(&archive);
        std::fs::write(root.join(format!("{}.tar.xz", s.id)), &archive).unwrap();
        std::fs::write(
            root.join(format!("{}.png", s.id)),
            faces_png(s.top, s.bottom, s.border),
        )
        .unwrap();
        packs.push(Included {
            id: s.id.into(),
            family: s.family.into(),
            variant: s.variant.into(),
            author: s.author.into(),
            license: s.license.into(),
            page: s.page.into(),
            source: format!("{}.tar.xz", s.id),
            source_sha256: sha256.clone(),
            style: s.style,
            swatch: s.swatch.into(),
            sha256,
        });
    }
    let index = serde_json::json!({ "format": 1, "packs": packs });
    std::fs::write(root.join("index.json"), serde_json::to_vec(&index).unwrap()).unwrap();
    cursor_core::collection::Collection::open(root).unwrap()
}

/// What a slow task says when it ends. Until then, the window goes on without it.
fn finish(task: iced::Task<Message>) -> Vec<Message> {
    use iced_test::futures::futures::{StreamExt, executor::block_on};
    use iced_test::runtime::{Action, task::into_stream};
    into_stream(task)
        .map(|stream| block_on(stream.collect::<Vec<_>>()))
        .unwrap_or_default()
        .into_iter()
        .filter_map(|action| match action {
            Action::Output(message) => Some(message),
            _ => None,
        })
        .collect()
}
fn end(app: &mut App, task: iced::Task<Message>) {
    for message in finish(task) {
        let _ = app.update(message);
    }
}
trait Opening {
    /// With the packs of the program and their pictures.
    fn open_with(self, collection: cursor_core::collection::Collection) -> App;
}
impl Opening for App {
    fn open_with(self, collection: cursor_core::collection::Collection) -> App {
        let mut app = self.with_collection(collection);
        let task = app.begin();
        end(&mut app, task);
        app
    }
}
/// Says it and waits for all of it.
fn say(app: &mut App, message: Message) {
    let task = app.update(message);
    end(app, task);
}

/// Whether all of it can be seen.
fn whole(bounds: iced::Rectangle, visible: Option<iced::Rectangle>) -> bool {
    visible.is_some_and(|seen| {
        (seen.width - bounds.width).abs() < 0.01 && (seen.height - bounds.height).abs() < 0.01
    })
}

fn gallery_shot(app: &mut App, size: (f32, f32), name: &str) {
    let _ = app.update(Message::Wide(size.0));
    if let Some(folder) = std::env::var_os("PUNTEROLA_GALLERY_SHOTS") {
        std::fs::create_dir_all(&folder).unwrap();
        assert!(
            look(app, size)
                .snapshot(&app.theme())
                .unwrap()
                .matches_image(Path::new(&folder).join(name))
                .unwrap()
        );
    }
}

#[test]
fn gallery_wears_switches_variant_deduplicates_restores_and_handles_damage() {
    let temp = tempfile::tempdir().unwrap();
    let col_dir = temp.path().join("included");
    let app_dir = temp.path().join("app");
    let collection = build_collection(&col_dir);
    let mut app = App::new(&app_dir, Box::new(MemorySystem::default()), true, Lang::Es)
        .unwrap()
        .open_with(collection.clone());

    // Starts on Gallery with Cursores and Descubrir in sidebar.
    assert!(sees(&app, "Cursores") && sees(&app, "Descubrir"));
    assert!(sees(
        &app,
        "Elige uno con un clic. Podrás volver a tus cursores cuando quieras."
    ));
    assert!(
        look(&app, WIDE).find("Más packs").is_err() && look(&app, WIDE).find("More packs").is_err()
    );
    assert!(
        sees(&app, "Brisa") && sees(&app, "Albor") && sees(&app, "Prisma") && sees(&app, "Trazo")
    );
    // Bibata_Cursor is in our synthetic collection, so it must not appear in Descubrir.
    press(&mut app, "Descubrir");
    assert!(look(&app, WIDE).find("Bibata").is_err());
    press(&mut app, "Cursores");

    // Gallery screenshots: light/dark, ES/EN, wide/narrow.
    for (lang, tongue) in [(Lang::Es, "es"), (Lang::En, "en")] {
        let _ = app.update(Message::Language(lang));
        for (surface, tone) in [(Surface::Carbon, "dark"), (Surface::Alabaster, "light")] {
            let _ = app.update(Message::Theme(surface));
            gallery_shot(&mut app, WIDE, &format!("galeria-{tongue}-{tone}-1240x780"));
            gallery_shot(
                &mut app,
                NARROW,
                &format!("galeria-{tongue}-{tone}-900x600"),
            );
        }
    }
    let _ = app.update(Message::Wide(WIDE.0));
    let _ = app.update(Message::Language(Lang::Es));
    let _ = app.update(Message::Theme(Surface::Carbon));

    // Previewing a pack from the card opens Page::Pack with author & license without saving to library.
    say(&mut app, Message::GalleryPreview(0));
    assert!(sees(&app, "Probarlos"));
    assert!(
        sees(&app, "Brisa Cian") && sees(&app, "Nirela · MIT") && sees(&app, "Página del autor")
    );
    assert!(sees(&app, "Cursores") && sees(&app, "Usar este pack"));
    let lib = cursor_core::library::Library::open(app_dir.join("packs")).unwrap();
    assert_eq!(lib.list().unwrap().len(), 0);
    gallery_shot(&mut app, WIDE, "galeria-detalle-es-dark");
    press(&mut app, "Cursores");
    assert!(sees(
        &app,
        "Elige uno con un clic. Podrás volver a tus cursores cuando quieras."
    ));

    // Search and style filter.
    press(&mut app, "Clásicos");
    assert!(sees(&app, "Albor") && look(&app, WIDE).find("Brisa").is_err());
    press(&mut app, "Todos");
    let _ = app.update(Message::GalleryWanted("prisma".into()));
    assert!(sees(&app, "Prisma") && look(&app, WIDE).find("Albor").is_err());
    let _ = app.update(Message::Escape);
    assert!(sees(&app, "Brisa") && sees(&app, "Prisma"));

    // One-click wear adds Brisa Cian to the library and shows it in the gallery status.
    say(&mut app, Message::GalleryWear(0));
    assert!(sees(&app, "Ahora llevas Brisa Cian"));
    assert!(sees(&app, "En uso"));
    assert!(sees(&app, "Volver a mis cursores"));
    assert_eq!(lib.list().unwrap().len(), 1);
    gallery_shot(&mut app, WIDE, "galeria-en-uso-es-dark-1240x780");
    gallery_shot(&mut app, NARROW, "galeria-en-uso-es-dark-900x600");
    let _ = app.update(Message::Theme(Surface::Alabaster));
    gallery_shot(&mut app, WIDE, "galeria-en-uso-es-light-1240x780");
    let _ = app.update(Message::Theme(Surface::Carbon));
    let _ = app.update(Message::Wide(WIDE.0));

    // Switch swatch to Ámbar (variant 1) and wear it.
    let _ = app.update(Message::GalleryVariant(0, 1));
    assert!(sees(&app, "Ámbar") && sees(&app, "Usar"));
    say(&mut app, Message::GalleryWear(0));
    assert!(sees(&app, "Ahora llevas Brisa Ámbar"));
    assert_eq!(lib.list().unwrap().len(), 2);

    // Repeating Brisa Cian must NOT duplicate in library.
    let _ = app.update(Message::GalleryVariant(0, 0));
    say(&mut app, Message::GalleryWear(0));
    assert_eq!(lib.list().unwrap().len(), 2);

    // Removing a pack from Mis packs and wearing it again brings it back without duplicating.
    let _ = app.update(Message::GalleryVariant(0, 1));
    say(&mut app, Message::GalleryPreview(0));
    press(&mut app, "\u{E74D}");
    assert_eq!(lib.list().unwrap().len(), 1);
    press(&mut app, "Cursores");
    let _ = app.update(Message::GalleryVariant(0, 1));
    say(&mut app, Message::GalleryWear(0));
    assert_eq!(lib.list().unwrap().len(), 2);

    // Restore my cursors goes all the way back to before the very first change!
    press(&mut app, "Volver a mis cursores");
    assert!(sees(&app, "Los cursores vuelven a estar como antes."));
    assert!(look(&app, WIDE).find("En uso").is_err());
    assert!(look(&app, WIDE).find("Volver a mis cursores").is_err());

    // Damaged included pack shows plain message and leaves library/history untouched.
    let history = cursor_core::history::History::open(app_dir.join("history")).unwrap();
    let count_before = lib.list().unwrap().len();
    let history_before = history.list().unwrap();
    std::fs::write(col_dir.join("trazo-bosque.tar.xz"), b"corrupt").unwrap();
    say(&mut app, Message::GalleryWear(3));
    assert!(sees(
        &app,
        "Este pack incluido está dañado o falta. No se ha cambiado nada."
    ));
    assert_eq!(lib.list().unwrap().len(), count_before);
    assert_eq!(history.list().unwrap(), history_before);
    assert!(look(&app, WIDE).find("En uso").is_err());
}

#[test]
fn gallery_preview_wear_moves_to_in_use_and_system_state_restores() {
    let temp = tempfile::tempdir().unwrap();
    let col_dir = temp.path().join("included");
    let app_dir = temp.path().join("app");
    let collection = build_collection(&col_dir);
    let desktop = Desktop::default();
    let names: Vec<&str> = Role::ALL.iter().map(|r| r.name()).collect();
    let initial = desktop.read(&names).unwrap();

    let mut app = App::new(&app_dir, Box::new(desktop.clone()), true, Lang::Es)
        .unwrap()
        .open_with(collection.clone());

    // Open preview and apply from inspector directly.
    say(&mut app, Message::GalleryPreview(0));
    assert!(sees(&app, "Probarlos"));
    assert!(sees(&app, "Usar este pack"));
    let task = app.update(Message::Wear);
    assert!(sees(&app, "Poniendo…"));
    assert_eq!(desktop.read(&names).unwrap(), initial);
    end(&mut app, task);
    assert!(sees(&app, "Lo llevas puesto"));
    assert_ne!(desktop.read(&names).unwrap(), initial);

    // Back to gallery, wear another variant, then restore all the way back to initial state.
    press(&mut app, "Cursores");
    let _ = app.update(Message::GalleryVariant(0, 1));
    say(&mut app, Message::GalleryWear(0));
    assert_ne!(desktop.read(&names).unwrap(), initial);

    press(&mut app, "Volver a mis cursores");
    assert_eq!(desktop.read(&names).unwrap(), initial);
}

#[test]
fn gallery_try_on_draws_different_faces_without_sending_messages() {
    let temp = tempfile::tempdir().unwrap();
    let col_dir = temp.path().join("included");
    let app_dir = temp.path().join("app");
    let collection = build_collection(&col_dir);
    let mut app = App::new(&app_dir, Box::new(MemorySystem::default()), true, Lang::Es)
        .unwrap()
        .open_with(collection);
    let _ = app.update(Message::Wide(WIDE.0));

    // Locate the first card's stage: just above its family name "Brisa".
    let name_bounds = {
        let mut ui = look(&app, WIDE);
        ui.find("Brisa").unwrap().visible_bounds().unwrap()
    };
    let stage_left = name_bounds.x;
    let stage_width = 278.0; // Conservative width inside the first card at 1240 px.
    let stage_y = name_bounds.y - 48.0;
    let first_fifth = Point::new(stage_left + stage_width * 0.1, stage_y);
    let second_fifth = Point::new(stage_left + stage_width * 0.3, stage_y);
    let outside = Point::new(10.0, 10.0);

    let capture = |at: Point, shot_name: Option<&str>| {
        let mut ui = look(&app, WIDE);
        ui.point_at(at);
        ui.simulate([iced::Event::Mouse(mouse::Event::CursorMoved {
            position: at,
        })]);
        let messages: Vec<Message> = ui.into_messages().collect();
        assert!(
            messages.is_empty(),
            "moving over the sample emitted {messages:?}"
        );
        let mut ui = look(&app, WIDE);
        ui.point_at(at);
        let snap = ui.snapshot(&app.theme()).unwrap();
        if let (Some(folder), Some(name)) =
            (std::env::var_os("PUNTEROLA_TARJETAS_SHOTS"), shot_name)
        {
            std::fs::create_dir_all(&folder).unwrap();
            assert!(snap.matches_image(Path::new(&folder).join(name)).unwrap());
        }
        snap
    };

    let rest = capture(outside, None);
    let one = capture(first_fifth, Some("tryon-1-flecha-dark-1240x780"));
    let two = capture(second_fifth, Some("tryon-2-mano-dark-1240x780"));
    let rest_hash = temp.path().join("rest");
    let one_hash = temp.path().join("one");
    assert!(rest.matches_hash(&rest_hash).unwrap());
    assert!(
        !one.matches_hash(&rest_hash).unwrap(),
        "hovering first fifth must draw the arrow face"
    );
    assert!(
        !two.matches_hash(&rest_hash).unwrap(),
        "hovering second fifth must draw the hand face"
    );
    assert!(one.matches_hash(&one_hash).unwrap());
    assert!(
        !two.matches_hash(&one_hash).unwrap(),
        "first and second fifth must show different faces"
    );
}

#[test]
fn gallery_six_families_show_two_complete_rows_at_900x600() {
    use cursor_core::collection::Included;
    let temp = tempfile::tempdir().unwrap();
    let col_dir = temp.path().join("included");
    let app_dir = temp.path().join("app");
    std::fs::create_dir_all(&col_dir).unwrap();
    let base = [
        ("uno", "Uno", "#2AD9C5", "#8AF5E6", "#12A594"),
        ("dos", "Dos", "#F08C1E", "#FFD9A0", "#F08C1E"),
        ("tres", "Tres", "#7E57E0", "#DCCBFF", "#7E57E0"),
        ("cuatro", "Cuatro", "#E8505B", "#FFB9B9", "#E8505B"),
        ("cinco", "Cinco", "#3E9BE8", "#C3E4FF", "#3E9BE8"),
        ("seis", "Seis", "#39A97C", "#97F0CA", "#228B62"),
    ];
    let mut packs = Vec::new();
    for (id, family, swatch, top, bottom) in base {
        let mut entries = Vec::new();
        for role in Role::ALL {
            let concept = Concept {
                fill: [top.into(), bottom.into()],
                border: "#1D1A27".into(),
                ..Concept::sample(role)
            };
            let ptr = concept.draw(&[32]).unwrap();
            let ext = if ptr.is_animated() { "ani" } else { "cur" };
            entries.push((format!("{id}/{}.{ext}", role.name()), write(&ptr).unwrap()));
        }
        let archive = xz_uncompressed(&tar_bytes(&entries));
        let sha256 = sha256_hex(&archive);
        std::fs::write(col_dir.join(format!("{id}.tar.xz")), &archive).unwrap();
        std::fs::write(
            col_dir.join(format!("{id}.png")),
            faces_png(top, bottom, "#1D1A27"),
        )
        .unwrap();
        packs.push(Included {
            id: id.into(),
            family: family.into(),
            variant: String::new(),
            author: "Nirela".into(),
            license: "MIT".into(),
            page: format!("https://example.invalid/{id}"),
            source: format!("{id}.tar.xz"),
            source_sha256: sha256.clone(),
            style: Style::Minimal,
            swatch: swatch.into(),
            sha256,
        });
    }
    let index = serde_json::json!({ "format": 1, "packs": packs });
    std::fs::write(
        col_dir.join("index.json"),
        serde_json::to_vec(&index).unwrap(),
    )
    .unwrap();
    let collection = cursor_core::collection::Collection::open(&col_dir).unwrap();
    let mut app = App::new(&app_dir, Box::new(MemorySystem::default()), true, Lang::Es)
        .unwrap()
        .open_with(collection);
    let _ = app.update(Message::Wide(NARROW.0));

    let last_card = {
        let mut ui = look(&app, NARROW);
        // At 900x600 there are 2 columns, so "Cuatro" ends the second row.
        ui.find("Cuatro").unwrap().visible_bounds().unwrap()
    };
    // Account for gap (10) + action row (32) + card bottom padding (12) + window bottom margin (10).
    let row_bottom = last_card.y + last_card.height + 54.0;
    assert!(
        row_bottom <= NARROW.1 - 10.0,
        "second row should fit completely at 900x600: bottom={row_bottom}, limit={}",
        NARROW.1 - 10.0
    );
    // Capture the 6-family compact card views in light and dark, wide and narrow.
    if let Some(folder) = std::env::var_os("PUNTEROLA_TARJETAS_SHOTS") {
        std::fs::create_dir_all(&folder).unwrap();
        for (surface, tone) in [(Surface::Carbon, "dark"), (Surface::Alabaster, "light")] {
            let _ = app.update(Message::Theme(surface));
            for size in [WIDE, NARROW] {
                let _ = app.update(Message::Wide(size.0));
                let name = format!("tarjetas-{tone}-{}x{}", size.0 as u32, size.1 as u32);
                assert!(
                    look(&app, size)
                        .snapshot(&app.theme())
                        .unwrap()
                        .matches_image(Path::new(&folder).join(name))
                        .unwrap()
                );
            }
        }
        // Also capture the "in use" card state.
        let _ = app.update(Message::Theme(Surface::Carbon));
        say(&mut app, Message::GalleryWear(0));
        assert!(sees(&app, "Ahora llevas Uno") && !sees(&app, "Poniendo…"));
        for size in [WIDE, NARROW] {
            let _ = app.update(Message::Wide(size.0));
            let name = format!("tarjetas-en-uso-dark-{}x{}", size.0 as u32, size.1 as u32);
            assert!(
                look(&app, size)
                    .snapshot(&app.theme())
                    .unwrap()
                    .matches_image(Path::new(&folder).join(name))
                    .unwrap()
            );
        }
    }
}

#[test]
fn real_included_packs_gallery_screenshots() {
    let Some(packs_dir) = std::env::var_os("PUNTEROLA_REAL_PACKS") else {
        return;
    };
    let Some(folder) = std::env::var_os("PUNTEROLA_TARJETAS_SHOTS") else {
        return;
    };
    let collection = cursor_core::collection::Collection::open(Path::new(&packs_dir)).unwrap();
    let first_family = collection.packs()[0].family.clone();
    let temp = tempfile::tempdir().unwrap();
    let mut app = App::new(
        temp.path(),
        Box::new(MemorySystem::default()),
        true,
        Lang::Es,
    )
    .unwrap()
    .open_with(collection);
    std::fs::create_dir_all(&folder).unwrap();
    for (surface, tone) in [(Surface::Carbon, "dark"), (Surface::Alabaster, "light")] {
        let _ = app.update(Message::Theme(surface));
        for size in [WIDE, NARROW] {
            let _ = app.update(Message::Wide(size.0));
            let name = format!("reales-{tone}-{}x{}", size.0 as u32, size.1 as u32);
            assert!(
                look(&app, size)
                    .snapshot(&app.theme())
                    .unwrap()
                    .matches_image(Path::new(&folder).join(name))
                    .unwrap()
            );
        }
    }
    // Also capture a real pack hovering over the first fifth (arrow) and second fifth (hand).
    let _ = app.update(Message::Theme(Surface::Carbon));
    let _ = app.update(Message::Wide(WIDE.0));
    let name_bounds = {
        let mut ui = look(&app, WIDE);
        ui.find(first_family.as_str())
            .unwrap()
            .visible_bounds()
            .unwrap()
    };
    for (slot, label, frac) in [(1, "flecha", 0.1), (2, "mano", 0.3)] {
        let at = Point::new(name_bounds.x + 280.0 * frac, name_bounds.y - 48.0);
        let mut ui = look(&app, WIDE);
        ui.point_at(at);
        ui.simulate([iced::Event::Mouse(mouse::Event::CursorMoved {
            position: at,
        })]);
        let name = format!("reales-tryon-{slot}-{label}-dark-1240x780");
        assert!(
            ui.snapshot(&app.theme())
                .unwrap()
                .matches_image(Path::new(&folder).join(name))
                .unwrap()
        );
    }
}

#[test]
fn gallery_all_thirteen_languages_screenshots() {
    let Some(folder) = std::env::var_os("PUNTEROLA_LANG_SHOTS") else {
        return;
    };
    let folder = Path::new(&folder);
    std::fs::create_dir_all(folder).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let col_dir = temp.path().join("included");
    let app_dir = temp.path().join("app");
    let collection = build_collection(&col_dir);
    let mut app = App::new(&app_dir, Box::new(MemorySystem::default()), true, Lang::Es)
        .unwrap()
        .open_with(collection);
    let _ = app.update(Message::Theme(Surface::Carbon));
    let _ = app.update(Message::Wide(NARROW.0));

    // Wear the first family so History has entries and card 0 shows "In use".
    say(&mut app, Message::GalleryWear(0));
    let _ = app.update(Message::Quiet);

    // Put the second family into the Applying state (pending task) so all 3 button states appear together.
    let _pending = app.update(Message::GalleryWear(1));

    for lang in Lang::ALL {
        let code = lang.code();
        let _ = app.update(Message::Language(lang));
        let _ = app.update(Message::Wide(NARROW.0));

        // 1. Gallery (shows "In use", "Applying…", and "Use" buttons together)
        let _ = app.update(Message::Go(Page::Gallery));
        let _ = app.update(Message::GalleryWear(1));
        assert!(
            look(&app, NARROW)
                .snapshot(&app.theme())
                .unwrap()
                .matches_image(folder.join(format!("{code}-gallery")))
                .unwrap()
        );

        // 2. Pack (leave gallery without cancelling wear first? Go cancels putting, which is fine)
        say(&mut app, Message::GalleryPreview(0));
        assert!(
            look(&app, NARROW)
                .snapshot(&app.theme())
                .unwrap()
                .matches_image(folder.join(format!("{code}-pack")))
                .unwrap()
        );

        // 3. Settings (shows 13-language selector with native names and scripts)
        let _ = app.update(Message::Go(Page::Settings));
        assert!(
            look(&app, NARROW)
                .snapshot(&app.theme())
                .unwrap()
                .matches_image(folder.join(format!("{code}-settings")))
                .unwrap()
        );

        // 4. History (shows relative time and restore button)
        let _ = app.update(Message::Go(Page::History));
        assert!(
            look(&app, NARROW)
                .snapshot(&app.theme())
                .unwrap()
                .matches_image(folder.join(format!("{code}-history")))
                .unwrap()
        );
    }
}

#[test]
fn without_a_collection_the_app_starts_in_my_packs() {
    let temp = tempfile::tempdir().unwrap();
    let app = App::new(
        temp.path(),
        Box::new(MemorySystem::default()),
        true,
        Lang::Es,
    )
    .unwrap()
    .open_with(cursor_core::collection::Collection::default());
    assert!(sees(&app, "Trae tu primer pack"));
    assert!(sees(&app, "Mis packs") && sees(&app, "Descubrir"));
    assert!(look(&app, WIDE).find("Cursores").is_err());
    assert!(look(&app, WIDE).find("Más packs").is_err());
}

#[test]
fn gallery_state_is_fixed_and_applies_once_after_the_archive_is_ready() {
    use cursor_core::history::History;
    use cursor_ui::{Reach, Why};

    let temp = tempfile::tempdir().unwrap();
    let collection = build_collection(&temp.path().join("included"));
    for (reach, lang, label, words) in [
        (Reach::Now, Lang::Es, "ahora-es", "Ahora llevas Brisa Cian"),
        (
            Reach::Now,
            Lang::En,
            "ahora-en",
            "You are wearing Brisa Cian",
        ),
        (
            Reach::Outside,
            Lang::Es,
            "x11-es",
            "En esta ventana lo verás cuando vuelvas a abrirla.",
        ),
        (
            Reach::NextSession,
            Lang::En,
            "sesion-en",
            "You will see it everywhere after you log out and back in.",
        ),
        (
            Reach::Never(Why::Variable),
            Lang::Es,
            "variable-es",
            "Tu sesión fija los cursores con XCURSOR_THEME.",
        ),
        (
            Reach::Never(Why::Desktop),
            Lang::En,
            "escritorio-en",
            "This desktop does not let them be changed from here.",
        ),
    ] {
        let root = temp.path().join(label);
        let history = History::open(root.join("history")).unwrap();
        let desktop = Desktop::default();
        let available = !matches!(reach, Reach::Never(_));
        let mut app = App::new(&root, Box::new(desktop.clone()), available, lang)
            .unwrap()
            .reaching(reach)
            .open_with(collection.clone());

        gallery_shot(&mut app, WIDE, &format!("estado-{label}-inicio-1240x780"));
        gallery_shot(&mut app, NARROW, &format!("estado-{label}-inicio-900x600"));
        if !available {
            assert!(look(&app, NARROW).find(words).is_ok());
            let mut ui = look(&app, NARROW);
            ui.click(lang.t("Usar", "Use")).unwrap();
            assert!(ui.into_messages().next().is_none());
            continue;
        }
        let card = |app: &App| look(app, NARROW).find("Brisa").unwrap().bounds();
        let before = card(&app);
        let task = app.update(Message::GalleryWear(0));
        assert!(
            look(&app, NARROW)
                .find(lang.t("Poniendo…", "Applying…"))
                .is_ok()
        );
        assert_eq!(card(&app), before);
        assert!(desktop.0.borrow().state.is_empty());
        assert!(history.list().unwrap().is_empty());

        say(&mut app, Message::GalleryWear(1));
        assert!(history.list().unwrap().is_empty());
        assert!(desktop.0.borrow().state.is_empty());
        if reach == Reach::Now {
            gallery_shot(
                &mut app,
                NARROW,
                &format!("estado-{label}-poniendo-900x600"),
            );
        }

        end(&mut app, task);
        let mut ui = look(&app, NARROW);
        assert_eq!(card(&app), before);
        assert!(ui.find(words).is_ok());
        assert!(ui.find(lang.t("En uso", "In use")).is_ok());
        assert!(ui.find(lang.t("Deshacer", "Undo")).is_err());
        let restore = ui
            .find(lang.t("Volver a mis cursores", "Restore my cursors"))
            .unwrap();
        let bounds = restore.bounds();
        let visible = restore.visible_bounds().unwrap();
        assert!((visible.width - bounds.width).abs() < 0.01);
        assert!((visible.height - bounds.height).abs() < 0.01);
        drop(ui);
        assert_eq!(history.list().unwrap().len(), 1);
        assert!(!desktop.0.borrow().state.is_empty());
        gallery_shot(&mut app, WIDE, &format!("estado-{label}-puesto-1240x780"));
        gallery_shot(&mut app, NARROW, &format!("estado-{label}-puesto-900x600"));
    }
}

#[test]
fn gallery_home_restores_the_start_of_the_chain_and_can_be_undone() {
    use cursor_core::history::History;

    let temp = tempfile::tempdir().unwrap();
    let collection = build_collection(&temp.path().join("included"));
    let key = "Arrow";
    let size = "kde:cursor-size";
    let state = |value: &str| State::from([(key.to_owned(), Value::Text(value.to_owned()))]);
    let size_state = State::from([(size.to_owned(), Value::Text("32".into()))]);
    for (scenario, external, second, expected) in [
        ("continuous", false, true, "original"),
        ("external", true, false, "original"),
        ("interrupted", true, true, "external"),
    ] {
        let root = temp.path().join(scenario);
        let history = History::open(root.join("history")).unwrap();
        let mut desktop = Desktop::default();
        desktop.write(&state("original")).unwrap();
        history.apply(&mut desktop, "A", state("a"), 1).unwrap();
        history
            .apply(&mut desktop, "Pointer size", size_state.clone(), 2)
            .unwrap();
        if external {
            desktop.write(&state("external")).unwrap();
        }
        if second {
            history.apply(&mut desktop, "B", state("b"), 3).unwrap();
        }
        let was = desktop.read(&[key]).unwrap();
        let mut app = App::new(&root, Box::new(desktop.clone()), true, Lang::Es)
            .unwrap()
            .open_with(collection.clone());

        if scenario == "external" {
            assert!(sees(&app, "Otro programa ha cambiado tus cursores."));
            gallery_shot(&mut app, WIDE, "estado-externo-es-1240x780");
            gallery_shot(&mut app, NARROW, "estado-externo-es-900x600");
            let _ = app.update(Message::Wide(WIDE.0));
        }
        press(&mut app, "Volver a mis cursores");
        assert_eq!(desktop.read(&[key]).unwrap(), state(expected), "{scenario}");
        assert_eq!(desktop.read(&[size]).unwrap(), size_state);
        assert!(!sees(&app, "Volver a mis cursores"));
        let reopened = App::new(&root, Box::new(desktop.clone()), true, Lang::Es)
            .unwrap()
            .open_with(collection.clone());
        assert!(!sees(&reopened, "Volver a mis cursores"));
        press(&mut app, "Deshacer");
        assert_eq!(desktop.read(&[key]).unwrap(), was);
        assert!(sees(&app, "Volver a mis cursores"));
    }
}

#[test]
fn gallery_home_leaves_an_uncertain_history_alone() {
    use cursor_core::history::{History, Phase};

    let temp = tempfile::tempdir().unwrap();
    let collection = build_collection(&temp.path().join("included"));
    let key = "Arrow";
    let state = |value: &str| State::from([(key.to_owned(), Value::Text(value.to_owned()))]);
    for scenario in [
        "lost",
        "unfinished",
        "left",
        "left-last",
        "newer",
        "changed-live",
        "other-desktop",
    ] {
        let root = temp.path().join(scenario);
        let folder = root.join("history");
        let history = History::open(&folder).unwrap();
        let mut desktop = Desktop::default();
        desktop.write(&state("original")).unwrap();
        let mut record = history.apply(&mut desktop, "A", state("a"), 1).unwrap();
        let json = folder.join("00000001.json");
        match scenario {
            "lost" => {
                record.lost.insert(key.to_owned());
            }
            "unfinished" => record.phase = Phase::Pending,
            _ => {}
        }
        std::fs::write(&json, serde_json::to_vec(&record).unwrap()).unwrap();
        if scenario == "left" {
            std::fs::rename(&json, folder.join("00000001.json.aside.left")).unwrap();
            history.apply(&mut desktop, "B", state("b"), 2).unwrap();
        }
        if scenario == "left-last" {
            history.apply(&mut desktop, "B", state("b"), 2).unwrap();
            let last = folder.join("00000002.json");
            std::fs::rename(&last, folder.join("00000002.json.aside.left")).unwrap();
        }
        let mut app = App::new(&root, Box::new(desktop.clone()), true, Lang::Es)
            .unwrap()
            .open_with(collection.clone());
        if scenario == "other-desktop" {
            app = app
                .with_theme_setting("kde:cursorTheme".into())
                .dressed_by(Box::new(|pack, _| pack.windows_state_for_lookup()));
        }
        if matches!(scenario, "lost" | "left" | "left-last") {
            assert!(sees(&app, "Volver a mis cursores"), "{scenario}");
            press(&mut app, "Volver a mis cursores");
            let expected = if scenario == "left" { "a" } else { "original" };
            assert_eq!(desktop.read(&[key]).unwrap(), state(expected));
            press(&mut app, "Deshacer");
            assert_eq!(
                desktop.read(&[key]).unwrap(),
                state(if scenario == "lost" { "a" } else { "b" })
            );
            continue;
        } else if matches!(scenario, "newer" | "changed-live") {
            assert!(sees(&app, "Volver a mis cursores"));
            desktop.write(&state("external")).unwrap();
            if scenario == "newer" {
                history.apply(&mut desktop, "B", state("b"), 2).unwrap();
            }
        } else {
            assert!(!sees(&app, "Volver a mis cursores"), "{scenario}");
        }
        let was = desktop.read(&[key]).unwrap();
        let changes = history.list().unwrap();
        let _ = app.update(Message::Home);
        assert_eq!(desktop.read(&[key]).unwrap(), was, "{scenario}");
        assert_eq!(history.list().unwrap(), changes, "{scenario}");
    }
}

#[test]
fn variable_blocks_wear_but_preserves_history_and_undo() {
    let temp = tempfile::tempdir().unwrap();
    let collection = build_collection(&temp.path().join("included"));
    let root = temp.path().join("app");
    let history = History::open(root.join("history")).unwrap();
    let mut desktop = Desktop::default();
    let state = |name: &str| State::from([("Arrow".into(), Value::Text(name.into()))]);
    desktop.write(&state("original")).unwrap();
    let change = history.apply(&mut desktop, "A", state("a"), 1).unwrap();
    let mut app = App::new(&root, Box::new(desktop.clone()), true, Lang::Es)
        .unwrap()
        .reaching(cursor_ui::Reach::Never(cursor_ui::Why::Variable))
        .open_with(collection);
    let _ = app.update(Message::Front(true));
    assert!(sees(&app, "Tu sesión fija los cursores con XCURSOR_THEME."));
    let _ = app.update(Message::GalleryWear(0));
    assert_eq!(desktop.read(&["Arrow"]).unwrap(), state("a"));
    let _ = app.update(Message::Go(Page::History));
    press(&mut app, "Volver a antes de esto");
    assert_eq!(desktop.read(&["Arrow"]).unwrap(), state("original"));
    assert_eq!(history.list().unwrap()[0].id, change.id);
    assert_eq!(history.list().unwrap()[0].phase, Phase::Undone);
}

#[test]
fn import_replaces_included_preview_and_wears_the_imported_pack() {
    let temp = tempfile::tempdir().unwrap();
    let collection = build_collection(&temp.path().join("included"));
    let root = temp.path().join("app");
    let mut app = App::new(&root, Box::new(Desktop::default()), true, Lang::Es)
        .unwrap()
        .open_with(collection.clone());
    say(&mut app, Message::GalleryPreview(0));
    assert!(sees(&app, "Brisa Cian"));
    let library = cursor_core::library::Library::open(root.join("packs")).unwrap();
    let imported = library
        .add(&collection.pack(&collection.packs()[2]).unwrap())
        .unwrap();
    let _ = app.update(Message::Brought(Ok(vec![imported.folder])));
    let _ = app.update(Message::Enter);
    assert!(sees(&app, &imported.info.name));
    press(&mut app, "Usar este pack");
    let history = History::open(root.join("history")).unwrap();
    assert_eq!(history.list().unwrap()[0].title, imported.info.name);
}

#[test]
fn gallery_refreshes_when_entering_and_when_focused() {
    let temp = tempfile::tempdir().unwrap();
    let collection = build_collection(&temp.path().join("included"));
    let desktop = Desktop::default();
    let mut app = App::new(temp.path(), Box::new(desktop.clone()), true, Lang::Es)
        .unwrap()
        .open_with(collection.clone());
    say(&mut app, Message::GalleryWear(0));
    assert!(sees(&app, "En uso"));
    let _ = app.update(Message::Go(Page::Settings));
    desktop
        .clone()
        .write(&State::from([(
            "Arrow".into(),
            Value::Text("external".into()),
        )]))
        .unwrap();
    let _ = app.update(Message::Find);
    assert!(sees(&app, "Otro programa ha cambiado tus cursores."));
    assert!(!sees(&app, "En uso"));
    desktop
        .clone()
        .write(
            &History::open(temp.path().join("history"))
                .unwrap()
                .list()
                .unwrap()[0]
                .after,
        )
        .unwrap();
    let _ = app.update(Message::Front(true));
    assert!(sees(&app, "En uso"));
}

#[test]
fn gallery_resumes_an_interrupted_change() {
    let temp = tempfile::tempdir().unwrap();
    let collection = build_collection(&temp.path().join("included"));
    let journal = temp.path().join("history");
    let history = History::open(&journal).unwrap();
    let mut desktop = Desktop::default();
    let old = State::from([("Arrow".into(), Value::Text("original".into()))]);
    desktop.write(&old).unwrap();
    let mut change = history
        .apply(
            &mut desktop,
            "A",
            State::from([("Arrow".into(), Value::Text("a".into()))]),
            1,
        )
        .unwrap();
    change.phase = Phase::Pending;
    std::fs::write(
        journal.join("00000001.json"),
        serde_json::to_vec(&change).unwrap(),
    )
    .unwrap();
    let mut app = App::new(temp.path(), Box::new(desktop.clone()), true, Lang::Es)
        .unwrap()
        .open_with(collection);
    assert!(sees(&app, "Un cambio quedó a medias."));
    for (size, name) in [
        (WIDE, "estado-a-medias-es-1240x780"),
        (NARROW, "estado-a-medias-es-900x600"),
    ] {
        let button = look(&app, size).find("Terminar de volver").unwrap();
        assert!(whole(button.bounds(), button.visible_bounds()));
        gallery_shot(&mut app, size, name);
    }
    let _ = app.update(Message::Wide(WIDE.0));
    press(&mut app, "Terminar de volver");
    assert_eq!(desktop.read(&["Arrow"]).unwrap(), old);
    assert_eq!(history.list().unwrap()[0].phase, Phase::Undone);
    assert!(!sees(&app, "Un cambio quedó a medias."));
}

#[test]
fn undo_cancels_wear_even_if_the_same_pack_is_requested_again() {
    let temp = tempfile::tempdir().unwrap();
    let collection = build_collection(&temp.path().join("included"));
    let mut desktop = Desktop::default();
    let history = History::open(temp.path().join("history")).unwrap();
    let change = history
        .apply(
            &mut desktop,
            "A",
            State::from([("Arrow".into(), Value::Text("a".into()))]),
            1,
        )
        .unwrap();
    let mut app = App::new(temp.path(), Box::new(desktop.clone()), true, Lang::Es)
        .unwrap()
        .open_with(collection.clone());
    let first = app.update(Message::GalleryWear(0));
    let _ = app.update(Message::Undo(change.id));
    assert!(!sees(&app, "Poniendo Brisa Cian…"));
    let second = app.update(Message::GalleryWear(0));
    end(&mut app, first);
    assert_eq!(history.list().unwrap().len(), 1);
    assert!(desktop.0.borrow().state.is_empty());
    end(&mut app, second);
    assert_eq!(history.list().unwrap().len(), 2);
    assert!(sees(&app, "En uso"));
}

#[test]
fn collection_rejects_an_invalid_unicode_swatch() {
    let temp = tempfile::tempdir().unwrap();
    build_collection(temp.path());
    let index = temp.path().join("index.json");
    let mut data: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&index).unwrap()).unwrap();
    data["packs"][0]["swatch"] = "a€bc".into();
    std::fs::write(index, serde_json::to_vec(&data).unwrap()).unwrap();
    assert!(cursor_core::collection::Collection::open(temp.path()).is_err());
}

/// Knows which files exist, as the real ones do.
struct Files(Desktop);
impl PointerSystem for Files {
    fn read(&self, names: &[&str]) -> cursor_core::Result<State> {
        self.0.read(names)
    }
    fn write(&mut self, values: &State) -> cursor_core::Result<()> {
        self.0.write(values)
    }
    fn announce(&mut self) -> cursor_core::Result<()> {
        self.0.announce()
    }
    fn check_resources(&self, values: &State) -> cursor_core::Result<()> {
        for value in values.values() {
            if let Value::Text(path) = value
                && !Path::new(path).is_file()
            {
                return Err(cursor_core::Error::MissingResource(path.into()));
            }
        }
        Ok(())
    }
}

#[test]
fn gallery_restores_values_of_files_deleted_after_application_and_says_which() {
    let temp = tempfile::tempdir().unwrap();
    let collection = build_collection(&temp.path().join("included"));
    let mut desktop = Files(Desktop::default());
    let state = |role: &str, file: &str| {
        let file = temp.path().join(file);
        std::fs::write(&file, "").unwrap();
        (
            role.to_owned(),
            Value::Text(file.to_string_lossy().into_owned()),
        )
    };
    let original = State::from([state("Arrow", "original.cur"), state("Hand", "kept.cur")]);
    desktop.write(&original).unwrap();
    let history = History::open(temp.path().join("history")).unwrap();
    let worn = State::from([state("Arrow", "worn.cur"), state("Hand", "hand.cur")]);
    history.apply(&mut desktop, "A", worn.clone(), 1).unwrap();
    std::fs::remove_file(temp.path().join("original.cur")).unwrap();
    let mut app = App::new(
        temp.path(),
        Box::new(Files(desktop.0.clone())),
        true,
        Lang::Es,
    )
    .unwrap()
    .open_with(collection);
    press(&mut app, "Volver a mis cursores");
    assert_eq!(desktop.read(&["Arrow", "Hand"]).unwrap(), original);
    assert!(sees(
        &app,
        "Se restauraron tus ajustes. Ya no están los archivos de: Flecha"
    ));
    // Now the pack has lost one too, and the notice cannot say that everything is as before.
    std::fs::remove_file(temp.path().join("hand.cur")).unwrap();
    press(&mut app, "Deshacer");
    assert_eq!(desktop.read(&["Arrow", "Hand"]).unwrap(), worn);
    assert!(sees(
        &app,
        "Se restauraron tus ajustes. Ya no están los archivos de: Enlace"
    ));
}

#[test]
fn unavailable_desktop_does_not_wear_or_poison_linux_history() {
    use cursor_core::history::History;

    // The following graphical session accepts Linux setting names, not Windows ones.
    struct LinuxRecords;
    impl PointerSystem for LinuxRecords {
        fn valid_record_state(&self, state: &State) -> bool {
            state.keys().all(|key| key == "xcursor:default")
        }
        fn read(&self, _: &[&str]) -> cursor_core::Result<State> {
            unreachable!()
        }
        fn write(&mut self, _: &State) -> cursor_core::Result<()> {
            unreachable!()
        }
        fn announce(&mut self) -> cursor_core::Result<()> {
            unreachable!()
        }
    }

    let temp = tempfile::tempdir().unwrap();
    let collection = build_collection(&temp.path().join("included"));
    let root = temp.path().join("app");
    let mut app = App::new(&root, Box::new(MemorySystem::default()), false, Lang::Es)
        .unwrap()
        .open_with(collection.clone());
    let _ = app.update(Message::GalleryWear(0));
    let falsely_worn = sees(&app, "Ahora llevas Brisa Cian");
    say(&mut app, Message::GalleryPreview(1));
    let _ = app.update(Message::Wear);

    let library = cursor_core::library::Library::open(root.join("packs")).unwrap();
    let history = History::open(root.join("history")).unwrap();
    let count = history.list().unwrap().len();
    let report = history.inspect(&LinuxRecords).unwrap();
    assert_eq!(
        (
            library.list().unwrap().len(),
            count,
            falsely_worn,
            report.blocked.is_some()
        ),
        (0, 0, false, false)
    );
    assert!(sees(
        &app,
        "Este escritorio no deja cambiar los cursores desde aquí."
    ));

    let local = collection.pack(&collection.packs()[0]).unwrap();
    library.add(&local).unwrap();
    let mut app = App::new(&root, Box::new(MemorySystem::default()), false, Lang::Es).unwrap();
    let _ = app.update(Message::Wear);
    assert_eq!(library.list().unwrap().len(), 1);
    assert!(history.list().unwrap().is_empty());
    assert!(!sees(&app, "Ahora llevas Brisa Cian"));
}

#[test]
fn leaving_the_gallery_drops_what_was_being_prepared() {
    let temp = tempfile::tempdir().unwrap();
    let collection = build_collection(&temp.path().join("included"));
    let desktop = Desktop::default();
    let root = temp.path().join("app");
    let mut app = App::new(&root, Box::new(desktop.clone()), true, Lang::Es)
        .unwrap()
        .open_with(collection);
    let left = || {
        std::fs::read_dir(root.join("packs"))
            .unwrap()
            .filter(|entry| entry.as_ref().unwrap().path().is_dir())
            .count()
    };
    for leave in [
        Message::Go(Page::Settings),
        Message::Go(Page::History),
        Message::GalleryVariant(0, 1),
        Message::GalleryPreview(1),
    ] {
        let wear = app.update(Message::GalleryWear(0));
        assert!(sees(&app, "Poniendo Brisa Cian…"));
        let after = app.update(leave);
        end(&mut app, wear);
        drop(after);
        assert!(desktop.0.borrow().state.is_empty());
        assert_eq!(left(), 0, "nothing stays in the library");
        let _ = app.update(Message::Go(Page::Gallery));
        let _ = app.update(Message::GalleryVariant(0, 0));
    }

    // The eye does not open anything by itself, and not at all once the page is another one.
    let eye = app.update(Message::GalleryPreview(0));
    assert!(!sees(&app, "Probarlos"));
    let _ = app.update(Message::Go(Page::Settings));
    end(&mut app, eye);
    assert!(!sees(&app, "Probarlos") && sees(&app, "Español"));

    // Of two eyes, the last one.
    let _ = app.update(Message::Go(Page::Gallery));
    let first = app.update(Message::GalleryPreview(0));
    let second = app.update(Message::GalleryPreview(1));
    end(&mut app, second);
    end(&mut app, first);
    assert!(sees(&app, "Albor Nieve") && !sees(&app, "Brisa Cian"));

    // Looking for another one is no longer waiting for the first.
    for change in [
        Message::GalleryWanted("prisma".into()),
        Message::Escape,
        Message::GalleryStyle(Some(Style::Classic)),
    ] {
        let _ = app.update(Message::Go(Page::Gallery));
        let eye = app.update(Message::GalleryPreview(0));
        let _ = app.update(change);
        end(&mut app, eye);
        assert!(!sees(&app, "Probarlos"));
    }
}

#[test]
fn a_pack_with_the_same_card_and_other_pointers_is_not_the_included_one() {
    let temp = tempfile::tempdir().unwrap();
    let collection = build_collection(&temp.path().join("included"));
    let root = temp.path().join("app");
    let open = || {
        App::new(&root, Box::new(MemorySystem::default()), true, Lang::Es)
            .unwrap()
            .open_with(collection.clone())
    };
    let library = cursor_core::library::Library::open(root.join("packs")).unwrap();
    let mut other = collection.pack(&collection.packs()[0]).unwrap();
    let arrow = other.pointers[&Role::Hand].clone();
    other.pointers.insert(Role::Arrow, arrow);
    let other = library.add(&other).unwrap();

    let desktop = Desktop::default();
    let mut app = App::new(&root, Box::new(desktop.clone()), true, Lang::Es)
        .unwrap()
        .open_with(collection.clone());
    let _ = app.update(Message::Go(Page::Library));
    let _ = app.update(Message::Wear);
    let _ = app.update(Message::Go(Page::Gallery));
    assert!(sees(&app, "Ahora llevas Brisa Cian") && !sees(&app, "En uso"));
    say(&mut app, Message::GalleryWear(0));
    assert!(sees(&app, "En uso"));
    let packs = library.list().unwrap();
    assert_eq!(packs.len(), 2);

    // It is known again after opening, without reading its archive.
    let used = || {
        let mut app = App::new(&root, Box::new(desktop.clone()), true, Lang::Es)
            .unwrap()
            .open_with(collection.clone());
        // What is not in the notes is looked at when the window is already there.
        let at_once = sees(&app, "En uso");
        say(&mut app, Message::Wide(WIDE.0));
        (at_once, sees(&app, "En uso"))
    };
    let archive = temp.path().join("included/brisa-cian.tar.xz");
    let whole = std::fs::read(&archive).unwrap();
    std::fs::write(&archive, b"damaged").unwrap();
    assert_eq!(used(), (true, true));
    // A library saved before those notes, or with broken ones, is compared again.
    let notes = root.join("included.json");
    std::fs::remove_file(&notes).unwrap();
    assert_eq!(used(), (false, false));
    std::fs::write(&archive, whole).unwrap();
    assert_eq!(used(), (false, true));
    assert_eq!(used(), (true, true));
    std::fs::write(&notes, b"{").unwrap();
    assert_eq!(used(), (false, true));
    let included = packs.iter().find(|p| p.folder != other.folder).unwrap();
    library.remove(included).unwrap();
    let mut app = open();
    say(&mut app, Message::GalleryWear(0));
    assert_eq!(library.list().unwrap().len(), 2);
}

#[test]
fn a_very_long_name_leaves_the_way_back_in_its_place() {
    let temp = tempfile::tempdir().unwrap();
    let collection = build_collection(&temp.path().join("included"));
    let library = cursor_core::library::Library::open(temp.path().join("packs")).unwrap();
    let mut pack = collection.pack(&collection.packs()[0]).unwrap();
    pack.info.name = "Mi colección de cursores heredada del ordenador de casa ".repeat(6);
    library.add(&pack).unwrap();
    let mut app = App::new(
        temp.path(),
        Box::new(MemorySystem::default()),
        true,
        Lang::Es,
    )
    .unwrap()
    .open_with(collection);
    let _ = app.update(Message::Go(Page::Library));
    let _ = app.update(Message::Wear);
    let _ = app.update(Message::Quiet);
    let _ = app.update(Message::Go(Page::Gallery));
    let words = format!("Ahora llevas {}", pack.info.name);
    for (size, name) in [
        (WIDE, "estado-nombre-largo-es-1240x780"),
        (NARROW, "estado-nombre-largo-es-900x600"),
    ] {
        let _ = app.update(Message::Wide(size.0));
        let mut ui = look(&app, size);
        let line = ui.find(words.as_str()).unwrap().bounds();
        let back = ui.find("Volver a mis cursores").unwrap();
        assert!(line.height < 20.0, "one line: {line:?}");
        assert!(line.x + line.width <= back.bounds().x);
        assert!(whole(back.bounds(), back.visible_bounds()));
        drop(ui);
        gallery_shot(&mut app, size, name);
    }
}

#[test]
fn an_interrupted_change_can_be_finished_without_the_file_of_before() {
    let temp = tempfile::tempdir().unwrap();
    let collection = build_collection(&temp.path().join("included"));
    let journal = temp.path().join("history");
    let history = History::open(&journal).unwrap();
    let gone = temp.path().join("gone.cur").to_string_lossy().into_owned();
    let state = |file: &str| State::from([("Arrow".into(), Value::Text(file.into()))]);
    let mut desktop = Files(Desktop::default());
    desktop.write(&state(&gone)).unwrap();
    let worn = temp.path().join("worn.cur");
    std::fs::write(&worn, "").unwrap();
    let after = state(&worn.to_string_lossy());
    let mut change = history.apply(&mut desktop, "A", after, 1).unwrap();
    // The file went away after the change was written down.
    change.lost.clear();
    change.phase = Phase::Pending;
    std::fs::write(
        journal.join("00000001.json"),
        serde_json::to_vec(&change).unwrap(),
    )
    .unwrap();
    let mut app = App::new(
        temp.path(),
        Box::new(Files(desktop.0.clone())),
        true,
        Lang::Es,
    )
    .unwrap()
    .open_with(collection);
    press(&mut app, "Terminar de volver");
    assert_eq!(desktop.read(&["Arrow"]).unwrap(), state(&gone));
    assert!(sees(
        &app,
        "Se restauraron tus ajustes. Ya no están los archivos de: Flecha"
    ));
    assert!(sees(&app, "Usar"));
}

/// A pack with the card of the first included one and another arrow.
fn impostor(collection: &cursor_core::collection::Collection) -> Pack {
    let mut pack = collection.pack(&collection.packs()[0]).unwrap();
    let hand = pack.pointers[&Role::Hand].clone();
    pack.pointers.insert(Role::Arrow, hand);
    pack
}

#[test]
fn what_the_eye_shows_is_what_is_used_even_with_wrong_notes() {
    let temp = tempfile::tempdir().unwrap();
    let collection = build_collection(&temp.path().join("included"));
    let first = &collection.packs()[0];
    let good = collection.pack(first).unwrap();
    for saved in [false, true] {
        let root = temp.path().join(format!("app-{saved}"));
        let library = cursor_core::library::Library::open(root.join("packs")).unwrap();
        let other = library.add(&impostor(&collection)).unwrap();
        if saved {
            library.add(&good).unwrap();
        }
        let notes = root.join("included.json");
        let name = other.folder.file_name().unwrap().to_str().unwrap();
        let wrong = serde_json::json!({ first.sha256.as_str(): name }).to_string();
        std::fs::write(&notes, wrong).unwrap();

        let desktop = Desktop::default();
        let mut app = App::new(&root, Box::new(desktop.clone()), true, Lang::Es)
            .unwrap()
            .open_with(collection.clone());
        say(&mut app, Message::GalleryPreview(0));
        assert!(sees(&app, "Brisa Cian"));
        assert!(!std::fs::read_to_string(&notes).unwrap().contains(name));
        say(&mut app, Message::Wear);
        assert!(sees(&app, "Lo llevas puesto"));
        let state = desktop.0.borrow().state.clone();
        let used = library
            .list()
            .unwrap()
            .into_iter()
            .find(|pack| pack.windows_state().unwrap() == state)
            .unwrap();
        assert!(used.has_contents(&good) && used.folder != other.folder);
        assert_eq!(library.list().unwrap().len(), 2);
    }
}

#[test]
fn two_windows_see_what_the_other_one_uses_and_keep_its_notes() {
    let temp = tempfile::tempdir().unwrap();
    let collection = build_collection(&temp.path().join("included"));
    let root = temp.path().join("app");
    let desktop = Desktop::default();
    let open = || {
        App::new(&root, Box::new(desktop.clone()), true, Lang::Es)
            .unwrap()
            .open_with(collection.clone())
    };
    let (mut one, mut two) = (open(), open());
    // What it looks for when it opens is over before the other one does anything.
    say(&mut one, Message::Wide(WIDE.0));
    say(&mut two, Message::GalleryWear(0));
    let looking = one.update(Message::Front(true));
    assert!(!sees(&one, "En uso"), "it is not compared in the window");
    end(&mut one, looking);
    assert!(sees(&one, "En uso"));

    // The second one does not know of this, and writes after it.
    say(&mut one, Message::GalleryWear(1));
    say(&mut two, Message::GalleryWear(2));
    let notes = std::fs::read(root.join("included.json")).unwrap();
    let notes: std::collections::BTreeMap<String, String> = serde_json::from_slice(&notes).unwrap();
    assert_eq!(notes.len(), 3);

    // The same pack, brought by hand to a library that did not have it.
    let root = temp.path().join("other");
    let mut app = App::new(&root, Box::new(Desktop::default()), true, Lang::Es)
        .unwrap()
        .open_with(collection.clone());
    let library = cursor_core::library::Library::open(root.join("packs")).unwrap();
    let brought = library
        .add(&collection.pack(&collection.packs()[0]).unwrap())
        .unwrap();
    say(&mut app, Message::Brought(Ok(vec![brought.folder])));
    say(&mut app, Message::Wear);
    say(&mut app, Message::Go(Page::Gallery));
    assert!(sees(&app, "En uso"));
}

#[test]
fn a_blocked_history_or_a_conflict_leads_to_the_history() {
    let temp = tempfile::tempdir().unwrap();
    let collection = build_collection(&temp.path().join("included"));
    for (scenario, conflict, blocked) in [
        ("conflict", true, false),
        ("both", true, true),
        ("pending", false, true),
        ("only-blocked", false, true),
    ] {
        let root = temp.path().join(scenario);
        let journal = root.join("history");
        let history = History::open(&journal).unwrap();
        let mut desktop = Desktop::default();
        let state = |name: &str| State::from([("Arrow".into(), Value::Text(name.into()))]);
        let mut change = history.apply(&mut desktop, "A", state("a"), 1).unwrap();
        if scenario != "only-blocked" {
            change.phase = Phase::Pending;
        }
        if conflict {
            change.phase = Phase::Conflict;
            change.conflicts.insert("Arrow".into());
        }
        let record = serde_json::to_vec(&change).unwrap();
        std::fs::write(journal.join("00000001.json"), record).unwrap();
        if blocked {
            std::fs::write(journal.join("00000002.json"), b"{").unwrap();
        }
        let mut app = App::new(&root, Box::new(desktop), true, Lang::Es)
            .unwrap()
            .open_with(collection.clone());
        assert!(!sees(&app, "Terminar de volver"), "{scenario}");
        press(&mut app, "Revisar en Historial");
        assert_eq!(sees(&app, "Seguir sin ese registro"), blocked, "{scenario}");
        assert_eq!(
            sees(&app, "Conservar cambios externos"),
            conflict,
            "{scenario}"
        );
    }
}

#[cfg(not(windows))]
#[test]
fn the_sizes_are_off_with_their_reason_when_the_session_fixes_the_theme() {
    struct Sized(MemorySystem);
    impl PointerSystem for Sized {
        fn read(&self, names: &[&str]) -> cursor_core::Result<State> {
            self.0.read(names)
        }
        fn cursor_size(&self) -> Option<(String, Option<String>)> {
            Some(("kde:cursor-size".into(), Some("24".into())))
        }
        fn write(&mut self, state: &State) -> cursor_core::Result<()> {
            self.0.write(state)
        }
        fn announce(&mut self) -> cursor_core::Result<()> {
            self.0.announce()
        }
    }
    use cursor_ui::{Reach, Why};
    let reason = "Tu sesión fija los cursores con XCURSOR_THEME.";
    for (reach, on) in [(Reach::Now, true), (Reach::Never(Why::Variable), false)] {
        let temp = tempfile::tempdir().unwrap();
        let system = Box::new(Sized(MemorySystem::default()));
        let mut app = App::new(temp.path(), system, true, Lang::Es)
            .unwrap()
            .reaching(reach);
        let _ = app.update(Message::Go(Page::Settings));
        let mut ui = look(&app, WIDE);
        ui.click("48").unwrap();
        assert_eq!(ui.into_messages().next().is_some(), on);
        assert_eq!(sees(&app, reason), !on);
        gallery_shot(&mut app, NARROW, &format!("estado-tamanos-{on}-es-900x600"));
    }
}

#[test]
fn the_gallery_keeps_the_room_for_its_pictures_and_they_come_at_once() {
    let temp = tempfile::tempdir().unwrap();
    let collection = build_collection(&temp.path().join("included"));
    let mut app = App::new(
        &temp.path().join("app"),
        Box::new(MemorySystem::default()),
        true,
        Lang::Es,
    )
    .unwrap()
    .with_collection(collection);
    let _ = app.update(Message::Wide(WIDE.0));
    let places = |app: &App| {
        let mut ui = look(app, WIDE);
        ["Cursores", "Brisa", "Usar"].map(|words| ui.find(words).unwrap().visible_bounds())
    };
    let picture = |app: &App| {
        let theme = app.theme();
        look(app, WIDE).snapshot(&theme).unwrap()
    };
    let before = places(&app);
    let empty = temp.path().join("empty");
    assert!(picture(&app).matches_hash(&empty).unwrap());

    let task = app.begin();
    let messages = finish(task);
    assert!(messages.len() <= 1, "every picture at once");
    for message in messages {
        let _ = app.update(message);
    }
    assert_eq!(places(&app), before, "nothing moves");
    assert!(!picture(&app).matches_hash(&empty).unwrap());
}

/// The pictures of the README and of the site, with the included packs: `PUNTEROLA_REAL_PACKS` and `PUNTEROLA_DOCS_SHOTS`.
#[test]
fn pictures_for_the_documents() {
    let (Some(packs), Some(folder)) = (
        std::env::var_os("PUNTEROLA_REAL_PACKS"),
        std::env::var_os("PUNTEROLA_DOCS_SHOTS"),
    ) else {
        return;
    };
    let folder = Path::new(&folder);
    std::fs::create_dir_all(folder).unwrap();
    let keep = |app: &App, at: Option<Point>, name: String| {
        let mut ui = look(app, WIDE);
        if let Some(position) = at {
            ui.point_at(position);
            ui.simulate([iced::Event::Mouse(mouse::Event::CursorMoved { position })]);
        }
        let picture = ui.snapshot(&app.theme()).unwrap();
        assert!(picture.matches_image(folder.join(name)).unwrap());
    };
    for lang in [Lang::Es, Lang::En] {
        let code = lang.code();
        let temp = tempfile::tempdir().unwrap();
        let collection = cursor_core::collection::Collection::open(Path::new(&packs)).unwrap();
        let banana = collection
            .packs()
            .iter()
            .map(|pack| &pack.family)
            .collect::<Vec<_>>()
            .chunk_by(|a, b| a == b)
            .position(|family| family[0] == "Banana")
            .unwrap();
        let mut app = App::new(temp.path(), Box::new(MemorySystem::default()), true, lang)
            .unwrap()
            .open_with(collection);
        let _ = app.update(Message::Wide(WIDE.0));
        for (surface, tone) in [(Surface::Alabaster, "light"), (Surface::Carbon, "dark")] {
            let _ = app.update(Message::Theme(surface));
            keep(&app, None, format!("gallery-{tone}-{code}"));
        }
        let name = {
            let mut ui = look(&app, WIDE);
            ui.find("Banana").unwrap().visible_bounds().unwrap()
        };
        let hand = Point::new(name.x + 84.0, name.y - 48.0);
        keep(&app, Some(hand), format!("try-{code}"));
        say(&mut app, Message::GalleryPreview(banana));
        keep(&app, None, format!("pack-{code}"));
        let _ = app.update(Message::Go(Page::Gallery));
        say(&mut app, Message::GalleryWear(banana));
        keep(&app, None, format!("used-{code}"));
    }
}
