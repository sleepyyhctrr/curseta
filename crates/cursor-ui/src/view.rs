//! The window, with the parts of the family: a rail with sections, islands on it, a neutral selection, segmented controls,
//! and one coloured button at the end of the inspector.

use cursor_core::history::Phase;
use cursor_core::library::Installed;
use cursor_core::{Credit, Role, catalogue};
use iced::mouse::Interaction;
use iced::widget::{
    Column, Row, button, column, container, grid, image, mouse_area, pin, row, rule, scrollable,
    slider, space, stack, text, text_input, toggler, tooltip,
};
use iced::{Center, Color, Element, Fill, Font, Shrink, color, font};

use crate::picture::{Backdrop, SIDE};
use crate::{App, Lang, Message, Page, Surface, art};

type Piece<'a> = Element<'a, Message>;

const ICONS: Font = Font::with_name("Cromaleta Icons");

fn title<'a>(words: impl text::IntoFragment<'a>, size: u32) -> text::Text<'a> {
    text(words).size(size).font(Font {
        weight: font::Weight::Semibold,
        ..art::text_font()
    })
}
/// The same signs as Cromaleta, by their place in Segoe Fluent Icons.
fn sign<'a>(code: char, size: u32) -> text::Text<'a> {
    text(code).size(size).font(ICONS).line_height(1.0)
}
fn labelled<'a>(code: char, words: &'a str) -> Row<'a, Message> {
    row![sign(code, 15), text(words).size(13)]
        .spacing(9)
        .align_y(Center)
}

pub fn view(app: &App) -> Piece<'_> {
    let look = app.look;
    let middle = match app.page {
        Page::Library => library(app),
        Page::Pack => pack(app),
        Page::Catalogue => known(app),
        Page::History => history(app),
        Page::Concept => concept(app),
        Page::Settings => settings(app),
    };
    let mut centre = Column::new().push(container(middle).width(Fill).height(Fill));
    if let Some(notice) = &app.notice {
        let mut line = row![text(&notice.words).size(13).width(Fill)]
            .spacing(8)
            .align_y(Center);
        if notice.back.is_some() {
            line = line.push(
                button(labelled('\u{E7A7}', app.lang.t("Deshacer", "Undo")))
                    .padding([6, 11])
                    .style(look.plain())
                    .on_press(Message::Back),
            );
        }
        line = line.push(
            button(sign('\u{E711}', 13))
                .padding(8)
                .style(look.choice(false))
                .on_press(Message::Quiet),
        );
        centre = centre
            .push(
                container(
                    container(line)
                        .padding([7, 12])
                        .style(look.notice(notice.bad)),
                )
                .padding([0, 20])
                .width(Fill),
            )
            .push(space().height(16));
    }
    row![
        side(app),
        container(centre)
            .width(Fill)
            .height(Fill)
            .style(look.island(look.canvas))
    ]
    .push(inspector(app))
    .spacing(10)
    .padding(10)
    .height(Fill)
    .into()
}

fn side(app: &App) -> Piece<'_> {
    let (l, look) = (app.lang, app.look);
    let section = |words: &'static str| {
        container(text(words).size(12).color(look.quiet))
            .padding(iced::padding::top(12).bottom(5).left(10))
    };
    let page = |code: char, words: &'static str, page: Page| {
        let on = app.page == page || page == Page::Library && app.page == Page::Pack;
        button(labelled(code, words))
            .width(Fill)
            .padding([9, 11])
            .style(look.choice(on))
            .on_press(Message::Go(page))
    };
    let drop = match (app.busy, app.hover) {
        (true, _) => l.t("Añadiendo el pack…", "Adding the pack…"),
        (_, true) => l.t("Suéltalo", "Let it go"),
        _ => l.t(
            "Suelta un pack aquí o elige desde el equipo.",
            "Drop a pack here or choose it from the computer.",
        ),
    };
    let drop = button(
        column![
            sign('\u{E8B5}', 18),
            text(drop).size(12).align_x(Center).width(Fill)
        ]
        .spacing(8)
        .align_x(Center),
    )
    .width(Fill)
    .padding([14, 10])
    .style(look.plain())
    .on_press_maybe((!app.busy).then_some(Message::PickFile));
    let body = column![
        container(
            row![
                image(art::curseta()).width(28).height(28),
                title("Curseta", 15)
            ]
            .spacing(9)
            .align_y(Center)
        )
        .padding(iced::padding::left(7).top(5).bottom(4)),
        section(l.t("Packs", "Packs")),
        page('\u{E8F1}', l.t("Mis packs", "My packs"), Page::Library),
        page(
            '\u{E774}',
            l.t("Dónde conseguirlos", "Where to get them"),
            Page::Catalogue
        ),
        section(l.t("Crear", "Create")),
        page('\u{E790}', l.t("Conceptos", "Concepts"), Page::Concept),
        section(l.t("Gestión", "Manage")),
        page('\u{E81C}', l.t("Historial", "History"), Page::History),
        space::vertical(),
        drop,
        space().height(8),
        page('\u{E713}', l.t("Ajustes", "Settings"), Page::Settings),
    ]
    .spacing(2);
    container(body).width(186).height(Fill).into()
}

fn heading<'a>(
    app: &App,
    name: impl text::IntoFragment<'a>,
    count: Option<usize>,
    tools: impl Into<Piece<'a>>,
) -> Row<'a, Message> {
    row![title(name, 24)]
        .push(count.map(|n| text(n.to_string()).size(13).color(app.look.quiet)))
        .push(space::horizontal())
        .push(tools.into())
        .spacing(10)
        .align_y(Center)
}
fn page<'a>(head: Column<'a, Message>, body: impl Into<Piece<'a>>) -> Piece<'a> {
    column![
        head.spacing(14),
        scrollable(body).width(Fill).height(Fill).spacing(6)
    ]
    .spacing(18)
    .padding([18, 22])
    .into()
}
fn help<'a>(app: &App, words: &'a str) -> text::Text<'a> {
    text(words).size(13).color(app.look.muted)
}

/// One of several, in a groove.
fn segments<'a, T: Copy + PartialEq>(
    app: &App,
    chosen: T,
    all: impl IntoIterator<Item = (&'a str, T)>,
    say: impl Fn(T) -> Message,
) -> Piece<'a> {
    let look = app.look;
    let all = all.into_iter().map(|(words, value)| {
        button(text(words).size(12))
            .padding([6, 12])
            .style(look.choice(value == chosen))
            .on_press(say(value))
            .into()
    });
    container(Row::with_children(all).spacing(2))
        .padding(3)
        .style(look.groove())
        .into()
}

fn library(app: &App) -> Piece<'_> {
    let (l, look) = (app.lang, app.look);
    if app.packs.is_empty() {
        let get = button(labelled(
            '\u{E774}',
            l.t("Ver packs conocidos", "See known packs"),
        ))
        .padding([9, 14])
        .style(look.plain())
        .on_press(Message::Go(Page::Catalogue));
        let words = l.t(
            "Suelta en esta ventana el .zip o .tar tal como lo descargaste, o su carpeta.",
            "Drop the .zip or .tar on this window just as you downloaded it, or its folder.",
        );
        return container(
            column![
                title(l.t("Trae tu primer pack", "Bring your first pack"), 24),
                help(app, words),
                get
            ]
            .spacing(14)
            .align_x(Center),
        )
        .center(Fill)
        .padding(20)
        .into();
    }
    let tools = row![
        button(labelled('\u{E8B7}', l.t("Carpeta", "Folder")))
            .padding([9, 13])
            .style(look.plain())
            .on_press_maybe((!app.busy).then_some(Message::PickFolder)),
        button(labelled('\u{E8B5}', l.t("Importar", "Import")))
            .padding([9, 13])
            .style(look.plain())
            .on_press_maybe((!app.busy).then_some(Message::PickFile)),
    ]
    .spacing(8);
    let seen = app.seen();
    let search = text_input(
        l.t(
            "Buscar por nombre, autor o licencia",
            "Search by name, author or licence",
        ),
        &app.search,
    )
    .id(crate::SEARCH)
    .on_input(Message::Search)
    .size(13)
    .padding(iced::padding::all(10).left(38))
    .style(look.input());
    let search = stack![
        search,
        container(sign('\u{E721}', 14).color(look.quiet)).padding(iced::padding::left(13).top(12))
    ];
    let none = seen.is_empty().then(|| {
        help(
            app,
            l.t("Ningún pack se llama así.", "No pack has that name."),
        )
    });
    let tiles = seen
        .into_iter()
        .filter_map(|i| app.packs.get(i).map(|p| (i, p)))
        .map(|(i, pack)| {
            let faces = app.faces.get(i).into_iter().flatten().map(|handle| {
                container(image(handle.clone()).width(34).height(34))
                    .center_x(Fill)
                    .into()
            });
            let worn = Some(&pack.folder) == app.worn.as_ref();
            let below = if worn {
                row![sign('\u{E73E}', 11), text(l.t("En uso", "In use")).size(12)]
                    .spacing(5)
                    .align_y(Center)
            } else {
                row![
                    text(
                        pack.info
                            .license
                            .clone()
                            .or_else(|| pack.info.author.clone())
                            .unwrap_or_else(|| format!(
                                "{} {}",
                                pack.files.len(),
                                l.t("cursores", "pointers")
                            ))
                    )
                    .size(12)
                    .color(look.quiet)
                ]
            };
            // The pointers of a pack may be black or white, so what is behind them is in between.
            let stage = container(Row::with_children(faces).align_y(Center))
                .height(84)
                .center_y(84)
                .padding([0, 8])
                .width(Fill)
                .style(|_| container::Style {
                    background: Some(color!(0x767A84).into()),
                    border: iced::border::rounded(8),
                    ..container::Style::default()
                });
            button(
                column![
                    stage,
                    column![
                        text(&pack.info.name).size(13).align_x(Center).width(Fill),
                        below
                    ]
                    .spacing(3)
                    .align_x(Center)
                ]
                .spacing(10)
                .align_x(Center),
            )
            .padding(10)
            .width(Fill)
            .style(look.tile(app.selected == Some(i)))
            .on_press(Message::Select(i))
            .into()
        });
    page(
        column![
            heading(
                app,
                l.t("Mis packs", "My packs"),
                Some(app.packs.len()),
                tools
            ),
            search
        ],
        column![grid(tiles).fluid(230).spacing(10).height(Shrink)].push(none),
    )
}

fn pack(app: &App) -> Piece<'_> {
    let (l, look) = (app.lang, app.look);
    let Some(pack) = app.selected.and_then(|i| app.packs.get(i)) else {
        return library(app);
    };
    let back = button(sign('\u{E76B}', 14))
        .padding(9)
        .style(look.plain())
        .on_press(Message::Go(Page::Library));
    let head = row![
        back,
        container(title(&pack.info.name, 20).wrapping(text::Wrapping::None))
            .width(Fill)
            .clip(true),
        segments(
            app,
            app.trying,
            [
                (l.t("Verlos", "See them"), false),
                (l.t("Probarlos", "Try them"), true)
            ],
            Message::Trying
        )
    ]
    .spacing(12)
    .align_y(Center);
    if app.trying {
        return column![
            head,
            rehearsal(app),
            help(
                app,
                l.t(
                    "Solo se ven así dentro de este cuadro. Windows no se entera.",
                    "They only look like this inside of this frame. Windows does not notice."
                )
            )
        ]
        .spacing(16)
        .padding([18, 22])
        .into();
    }
    let tiles = Role::ALL.into_iter().map(|role| {
        let picture: Piece = match app.shown.get(&role).and_then(|p| p.at(app.clock)) {
            Some(handle) => image(handle).width(SIDE as f32).height(SIDE as f32).into(),
            None => container(
                text(l.t("El de Windows", "From Windows"))
                    .size(12)
                    .color(look.quiet),
            )
            .center(SIDE as f32)
            .into(),
        };
        let on = app.role == Some(role);
        button(
            column![
                picture,
                text(l.role(role))
                    .size(12)
                    .color(look.muted)
                    .align_x(Center)
            ]
            .spacing(7)
            .align_x(Center)
            .width(Fill),
        )
        .padding(9)
        .width(Fill)
        .style(look.tile(on))
        .on_press(Message::Role((!on).then_some(role)))
        .into()
    });
    page(
        column![head, tools(app)],
        grid(tiles).fluid(144).spacing(8).height(Shrink),
    )
}

/// How the pointers are looked at: what is behind them, their size and where they click.
fn tools(app: &App) -> Piece<'_> {
    let l = app.lang;
    row![
        segments(
            app,
            app.backdrop,
            [
                (l.t("Oscuro", "Dark"), Backdrop::Dark),
                (l.t("Claro", "Light"), Backdrop::Light),
                (l.t("Cuadrícula", "Checker"), Backdrop::Checker)
            ],
            Message::Backdrop
        ),
        sizes(app),
        toggler(app.hotspot)
            .label(l.t("Punto de clic", "Click point"))
            .text_size(12)
            .size(17)
            .spacing(8)
            .style(app.look.toggle())
            .on_toggle(Message::Hotspot),
    ]
    .spacing(10)
    .align_y(Center)
    .wrap()
    .vertical_spacing(8)
    .into()
}
fn sizes(app: &App) -> Piece<'_> {
    segments(
        app,
        app.side,
        [("32", 32), ("48", 48), ("64", 64), ("96", 96)],
        Message::Side,
    )
}

/// Places that ask for each pointer. The real one hides here, and the one of the pack follows the hand.
fn rehearsal(app: &App) -> Piece<'_> {
    let l = app.lang;
    let ask = |piece: Piece<'static>, role: Role| -> Piece<'static> {
        mouse_area(piece)
            .on_enter(Message::Zone(role))
            .on_exit(Message::Zone(Role::Arrow))
            .into()
    };
    let fill = |back: Color| {
        move |_: &iced::Theme| container::Style {
            background: Some(back.into()),
            ..container::Style::default()
        }
    };
    let words = |words: &'static str, colour: Color| -> Piece<'static> {
        text(words).size(14).color(colour).into()
    };
    let sheet = |back: Color, ink: Color, link: Color| {
        container(column![
            ask(words(l.t("Pasa por aquí como si leyeras. Este texto pide el puntero de escribir.", "Go over this as if you were reading. This text asks for the writing pointer."), ink), Role::IBeam),
            ask(words(l.t("Esto es un enlace", "This is a link"), link), Role::Hand),
            ask(words(l.t("Esto pide ayuda", "This asks for help"), ink), Role::Help),
        ].spacing(14)).padding(22).width(Fill).height(Fill).style(fill(back))
    };
    let spot = |words_: &'static str, role: Role, back: Color, ink: Color| {
        ask(
            container(words(words_, ink))
                .center(Fill)
                .style(fill(back))
                .into(),
            role,
        )
    };
    let (light, dark) = (color!(0xF7F7F4), color!(0x14181A));
    let places = column![
        row![
            sheet(color!(0xFBFBF9), dark, color!(0x0057BA)),
            sheet(color!(0x1A1D1F), light, color!(0x62B1FF))
        ]
        .height(iced::FillPortion(3)),
        row![
            spot(l.t("Ocupado", "Busy"), Role::Wait, color!(0x47606E), light),
            spot(
                l.t("Trabajando", "Working"),
                Role::AppStarting,
                color!(0x68805F),
                light
            ),
            spot(
                l.t("Aquí no", "Not here"),
                Role::No,
                color!(0x8A4A3D),
                light
            ),
            spot(
                l.t("Precisión", "Precision"),
                Role::Crosshair,
                color!(0xD5C6A0),
                dark
            ),
        ]
        .height(iced::FillPortion(2)),
        row![
            spot(l.t("Mover", "Move"), Role::SizeAll, color!(0xC5CCD4), dark),
            spot(l.t("Alto", "Height"), Role::SizeNS, color!(0x5B5378), light),
            spot(l.t("Ancho", "Width"), Role::SizeWE, color!(0x7A7F88), light),
            spot(l.t("Dibujar", "Draw"), Role::NWPen, color!(0x2F4A46), light),
        ]
        .height(iced::FillPortion(2)),
    ];
    let mut layers = stack![places].width(Fill).height(Fill).clip(true);
    let pointer = app
        .shown
        .get(&app.zone)
        .or_else(|| app.shown.get(&Role::Arrow))
        .and_then(|p| p.loose(app.clock));
    if let (Some(at), Some((handle, aim))) = (app.place, pointer) {
        let side = app.side as f32;
        layers = layers.push(
            pin(image(handle).width(side).height(side))
                .x(at.x - aim.0 * side)
                .y(at.y - aim.1 * side),
        );
    }
    column![
        sizes(app),
        mouse_area(layers)
            .on_move(|at| Message::Moved(Some(at)))
            .on_exit(Message::Moved(None))
            .interaction(Interaction::Hidden)
    ]
    .spacing(12)
    .height(Fill)
    .into()
}

const BETWEEN: Color = color!(0x767A84);

fn field<'a>(app: &App, name: &'a str, value: String) -> Piece<'a> {
    row![
        text(name).size(12).color(app.look.quiet).width(76),
        text(value).size(13).width(Fill)
    ]
    .spacing(8)
    .into()
}
fn stage<'a>(app: &App, role: Role) -> Piece<'a> {
    let picture: Piece = match app.shown.get(&role).and_then(|p| p.snug(app.clock)) {
        Some(handle) => image(handle).width(84).height(84).into(),
        None => text(app.lang.t("El de Windows", "From Windows"))
            .size(12)
            .color(color!(0x14181A))
            .into(),
    };
    container(picture)
        .center_x(Fill)
        .center_y(150)
        .style(|_| container::Style {
            background: Some(BETWEEN.into()),
            border: iced::border::rounded(12),
            ..container::Style::default()
        })
        .into()
}

/// On the right: the chosen pack or, inside of it, the chosen pointer.
fn inspector(app: &App) -> Option<Piece<'_>> {
    if !matches!(app.page, Page::Library | Page::Pack) {
        return None;
    }
    let pack = app.chosen()?;
    let body = match app.role.filter(|_| app.page == Page::Pack && !app.trying) {
        Some(role) => one(app, pack, role),
        None => about(app, pack),
    };
    let body = column![
        container(scrollable(body).height(Fill).spacing(4))
            .padding(18)
            .height(Fill),
        rule::horizontal(1).style(app.look.rule()),
        foot(app, pack)
    ];
    Some(
        container(body)
            .width(284)
            .height(Fill)
            .style(app.look.island(app.look.panel))
            .into(),
    )
}

/// What is known of a pack.
fn about<'a>(app: &'a App, pack: &'a Installed) -> Piece<'a> {
    let (l, look) = (app.lang, app.look);
    let info = &pack.info;
    let mixture = !info.mixed.is_empty();
    let moving = app.shown.values().filter(|p| p.beat().is_some()).count();
    let animated = if moving == 1 {
        l.t("animado", "animated")
    } else {
        l.t("animados", "animated")
    };
    let below = if mixture {
        l.t("Mezcla tuya", "A mixture of yours").to_owned()
    } else {
        info.author
            .clone()
            .unwrap_or_else(|| l.t("Autor sin indicar", "Author not given").into())
    };
    let mut body = column![
        column![
            title(&info.name, 15),
            text(below).size(12).color(look.quiet)
        ]
        .spacing(2),
        stage(app, Role::Arrow)
    ]
    .spacing(14);
    if !mixture {
        body = body.push(field(
            app,
            l.t("Licencia", "Licence"),
            info.license
                .clone()
                .unwrap_or_else(|| l.t("No la indica", "Not given").to_owned()),
        ));
    }
    body = body.push(field(
        app,
        l.t("Contenido", "Contents"),
        format!(
            "{} {} 17 · {moving} {animated}",
            pack.files.len(),
            l.t("de", "of")
        ),
    ));
    if mixture {
        // Every author keeps the credit, once each.
        let mut sources: Vec<_> = info.mixed.values().collect();
        sources.sort_by(|a, b| a.pack.cmp(&b.pack));
        sources.dedup();
        let mut list = column![
            text(l.t("Con cursores de", "With pointers from"))
                .size(12)
                .color(look.quiet)
        ]
        .spacing(7);
        for credit in sources {
            list = list.push(
                column![
                    text(&credit.pack).size(13),
                    text(credited(app, credit)).size(12).color(look.muted)
                ]
                .spacing(1),
            );
        }
        body = body.push(container(list).padding(12).width(Fill).style(look.card()));
    }
    if let Some(page) = info.source.as_ref().filter(|s| s.starts_with("https://")) {
        body = body.push(
            button(text(l.t("Página del autor", "Page of the author")).size(13))
                .padding(0)
                .style(look.link())
                .on_press(Message::Open(page.clone())),
        );
    }
    if !mixture
        && info.license.is_none()
        && let Some(known) = catalogue::by_name(&info.name)
    {
        let licence = known
            .license
            .unwrap_or_else(|| l.t("licencia sin comprobar", "licence not checked").into());
        let words = format!(
            "{} {} ({}, {}).",
            l.t("Por el nombre, parece", "By its name, it seems to be"),
            known.name,
            known.author,
            licence
        );
        body = body.push(
            container(
                column![
                    text(words).size(12).color(look.muted),
                    button(text(l.t("Comprobar en su página", "Check it on its page")).size(12))
                        .padding(0)
                        .style(look.link())
                        .on_press(Message::Open(known.page)),
                ]
                .spacing(6),
            )
            .padding(12)
            .width(Fill)
            .style(look.card()),
        );
    }
    let missing = 17 - pack.files.len();
    if missing > 0 {
        body = body.push(
            text(format!(
                "{missing} {}",
                l.t(
                    "seguirán siendo los de Windows.",
                    "will be the ones of Windows."
                )
            ))
            .size(12)
            .color(look.quiet),
        );
    }
    if app.page == Page::Library {
        body = body.push(
            button(
                container(labelled(
                    '\u{E7B3}',
                    l.t("Ver los 17 y probarlos", "See the 17 and try them"),
                ))
                .center_x(Fill),
            )
            .width(Fill)
            .padding(9)
            .style(look.plain())
            .on_press(Message::Go(Page::Pack)),
        );
    }
    body.into()
}

fn credited(app: &App, credit: &Credit) -> String {
    let known = |v: &Option<String>, or: &'static str| v.clone().unwrap_or_else(|| or.to_owned());
    format!(
        "{} · {}",
        known(
            &credit.author,
            app.lang.t("autor sin indicar", "author not given")
        ),
        known(
            &credit.license,
            app.lang.t("licencia sin indicar", "licence not given")
        )
    )
}

/// One pointer, and the same one in the other packs.
fn one<'a>(app: &'a App, pack: &'a Installed, role: Role) -> Piece<'a> {
    let (l, look) = (app.lang, app.look);
    let head = column![
        title(l.role(role), 15),
        text(pack.info.credit(role).pack).size(12).color(look.quiet)
    ]
    .spacing(2);
    let mut body = column![head, stage(app, role)].spacing(14);
    if let Some(picture) = app.shown.get(&role) {
        let sizes = picture.sizes();
        let words = match sizes.as_slice() {
            [only] => format!("{only} px"),
            [first, .., last] => {
                format!("{} {first} {} {last} px", l.t("De", "From"), l.t("a", "to"))
            }
            [] => String::new(),
        };
        body = body.push(field(app, l.t("Tamaños", "Sizes"), words));
    }
    let others: Vec<Piece> = app
        .packs
        .iter()
        .enumerate()
        .filter(|(_, p)| p.folder != pack.folder && p.info.mixed.is_empty())
        .filter_map(|(i, other)| {
            let handle = app.alike.get(&(i, role))?.clone();
            let small = container(image(handle).width(26).height(26))
                .center(38)
                .style(|_| container::Style {
                    background: Some(BETWEEN.into()),
                    border: iced::border::rounded(8),
                    ..container::Style::default()
                });
            Some(
                button(
                    row![small, text(&other.info.name).size(13)]
                        .spacing(10)
                        .align_y(Center),
                )
                .padding(5)
                .width(Fill)
                .style(look.choice(false))
                .on_press(Message::Swap(i))
                .into(),
            )
        })
        .collect();
    let words = if others.is_empty() {
        l.t(
            "Cuando tengas otro pack con este cursor, podrás ponerlo aquí.",
            "When you have another pack with this pointer, you will be able to put it here.",
        )
    } else {
        l.t(
            "Cambiarlo por el de otro pack. El original no se toca.",
            "Take the one of another pack. The original stays as it is.",
        )
    };
    body.push(text(words).size(12).color(look.muted))
        .push(Column::with_children(others).spacing(2))
        .into()
}

/// The button that wears the pack, and the way back.
fn foot<'a>(app: &'a App, pack: &'a Installed) -> Piece<'a> {
    let (l, look) = (app.lang, app.look);
    let worn = Some(&pack.folder) == app.worn.as_ref();
    let wear = button(
        container(labelled(
            '\u{E73E}',
            if worn {
                l.t("En uso", "In use")
            } else {
                l.t("Usar este pack", "Use this pack")
            },
        ))
        .center_x(Fill),
    )
    .width(Fill)
    .padding(11)
    .style(look.main())
    .on_press_maybe((!worn).then_some(Message::Wear));
    let remove = button(sign('\u{E74D}', 15))
        .padding(11)
        .style(look.plain())
        .on_press_maybe((!worn).then_some(Message::Remove));
    let remove = tooltip(
        remove,
        container(
            text(if worn {
                l.t("Está en uso", "It is in use")
            } else {
                l.t("Quitar de la biblioteca", "Take out of the library")
            })
            .size(12),
        )
        .padding([6, 10])
        .style(look.card()),
        tooltip::Position::Top,
    );
    let mut foot = column![row![wear, remove].spacing(8)].spacing(8);
    if let Some(change) = app.last() {
        foot = foot.push(
            button(
                container(labelled(
                    '\u{E7A7}',
                    l.t("Volver a los de antes", "Go back to the previous ones"),
                ))
                .center_x(Fill),
            )
            .width(Fill)
            .padding(9)
            .style(look.plain())
            .on_press(Message::Undo(change.id)),
        );
    }
    foot = foot.push(
        text(if app.real {
            l.t(
                "Cambia los cursores de Windows. Se puede deshacer siempre.",
                "It changes the pointers of Windows. It can always be undone.",
            )
        } else {
            l.t(
                "Ensayo: en este sistema todavía no se cambian los cursores.",
                "Rehearsal: on this system the pointers are not changed yet.",
            )
        })
        .size(12)
        .color(look.quiet),
    );
    container(foot).padding(18).into()
}

fn line<'a>(app: &App, name: String, below: String, action: Option<Piece<'a>>) -> Piece<'a> {
    let words = column![title(name, 14), text(below).size(12).color(app.look.quiet)]
        .spacing(3)
        .width(Fill);
    container(row![words].push(action).spacing(12).align_y(Center))
        .padding([12, 16])
        .width(Fill)
        .style(app.look.card())
        .into()
}

fn known(app: &App) -> Piece<'_> {
    let (l, look) = (app.lang, app.look);
    let list = catalogue::all().unwrap_or_default().into_iter().map(|k| {
        let licence = k
            .license
            .unwrap_or_else(|| l.t("Licencia sin comprobar", "Licence not checked").into());
        let open = button(labelled(
            '\u{E8A7}',
            l.t("Abrir su página", "Open its page"),
        ))
        .padding([8, 12])
        .style(look.plain())
        .on_press(Message::Open(k.page));
        line(
            app,
            k.name,
            format!("{} · {licence}", k.author),
            Some(open.into()),
        )
    });
    let words = l.t("Curseta no reparte cursores de otros. Descárgalos de su autor y suéltalos en esta ventana.", "Curseta does not hand out the work of others. Get them from their author and drop them on this window.");
    page(
        column![
            heading(
                app,
                l.t("Dónde conseguirlos", "Where to get them"),
                None,
                space()
            ),
            help(app, words)
        ],
        Column::with_children(list).spacing(8),
    )
}

fn history(app: &App) -> Piece<'_> {
    let (l, look) = (app.lang, app.look);
    let mut list = Column::new().spacing(8);
    for change in &app.changes {
        let done = change.phase == Phase::Applied;
        let back = done.then(|| {
            button(labelled(
                '\u{E7A7}',
                l.t("Volver a antes de esto", "Go back to before this"),
            ))
            .padding([8, 12])
            .style(look.plain())
            .on_press(Message::GoBefore(change.id))
            .into()
        });
        let when = day(change.time);
        list = list.push(line(
            app,
            change.title.clone(),
            if done {
                when
            } else {
                format!("{when} · {}", l.t("deshecho", "undone"))
            },
            back,
        ));
    }
    if app.changes.is_empty() {
        list = list.push(help(
            app,
            l.t(
                "Todavía no has cambiado nada.",
                "You have not changed anything yet.",
            ),
        ));
    }
    page(
        column![
            heading(app, l.t("Historial", "History"), None, space()),
            help(
                app,
                l.t(
                    "Cada cambio guarda lo que había para devolverlo exacto.",
                    "Each change keeps what there was, to give it back exactly."
                )
            )
        ],
        list,
    )
}

/// The date in universal time, without a library for only this.
fn day(seconds: u64) -> String {
    let (days, clock) = ((seconds / 86_400) as i64, seconds % 86_400);
    let z = days + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    format!(
        "{}-{month:02}-{:02} {:02}:{:02} UTC",
        yoe + era * 400 + i64::from(month <= 2),
        doy - (153 * mp + 2) / 5 + 1,
        clock / 3600,
        clock / 60 % 60
    )
}

fn settings(app: &App) -> Piece<'_> {
    let l = app.lang;
    let names = Surface::ALL.map(|s| {
        (
            match s {
                Surface::Carbon => l.t("Carbón", "Carbon"),
                Surface::Alabaster => l.t("Alabastro", "Alabaster"),
                Surface::Sand => l.t("Arena Nirela", "Nirela Sand"),
                Surface::Indigo => l.t("Noche Índigo", "Indigo Night"),
                Surface::Forest => l.t("Bosque", "Forest"),
            },
            s,
        )
    });
    let group =
        |name: &'static str, piece: Piece<'static>| column![title(name, 14), piece].spacing(10);
    let theme = segments(app, app.surface, names, Message::Theme);
    let language = segments(
        app,
        l,
        [("Español", Lang::Es), ("English", Lang::En)],
        Message::Language,
    );
    let family = row![
        image(art::nirela()).width(40).height(40),
        column![title(l.t("Hecho con calma por Nirela", "Built with care by Nirela"), 14), help(app, l.t("De la misma familia que Cromaleta. Sin cuenta, sin telemetría y sin nada en segundo plano.", "From the same family as Cromaleta. No account, no telemetry and nothing left running."))].spacing(3),
    ].spacing(14).align_y(Center);
    page(
        column![heading(app, l.t("Ajustes", "Settings"), None, space())],
        column![
            group(l.t("Tema", "Theme"), theme),
            group(l.t("Idioma", "Language"), language),
            container(family)
                .padding(16)
                .width(Fill)
                .style(app.look.card()),
        ]
        .spacing(26),
    )
}

const COLOURS: [(&str, &str); 6] = [
    ("#8AF5E6", "#12A594"),
    ("#FFD9A0", "#F08C1E"),
    ("#C3E4FF", "#3E9BE8"),
    ("#FFB9B9", "#E8505B"),
    ("#DCCBFF", "#7E57E0"),
    ("#FFFFFF", "#C9CDD6"),
];

fn concept(app: &App) -> Piece<'_> {
    let (l, look) = (app.lang, app.look);
    let picture: Piece = match app.concept_shown.as_ref().and_then(|p| p.at(app.clock)) {
        Some(handle) => image(handle).width(240).height(240).into(),
        None => space().width(240).height(240).into(),
    };
    let roles = segments(
        app,
        app.concept.role,
        [
            Role::Arrow,
            Role::Hand,
            Role::IBeam,
            Role::Wait,
            Role::SizeAll,
        ]
        .map(|r| (l.role(r), r)),
        Message::ConceptRole,
    );
    let mut colours = Row::new().spacing(8);
    for (top, bottom) in COLOURS {
        let on = app.concept.fill[0] == top;
        colours = colours.push(
            button(space().width(20).height(20))
                .padding(3)
                .on_press(Message::ConceptColour(top, bottom))
                .style(move |_, _| button::Style {
                    background: bottom.parse().ok().map(iced::Background::Color),
                    border: iced::border::rounded(13).width(2).color(if on {
                        look.text
                    } else {
                        look.line
                    }),
                    ..button::Style::default()
                }),
        );
    }
    let (border, shadow) = (app.concept.border_width, app.concept.shadow);
    let name = |words: String| text(words).size(12).color(look.quiet);
    let controls = column![
        roles,
        column![name(l.t("Color", "Colour").into()), colours].spacing(8),
        column![
            name(format!("{} {border:.1}", l.t("Borde", "Border"))),
            slider(0.0..=4.0, border, Message::ConceptBorder)
                .step(0.1_f32)
                .style(look.slider())
        ]
        .spacing(6),
        column![
            name(format!(
                "{} {:.0} %",
                l.t("Sombra", "Shadow"),
                shadow * 100.0
            )),
            slider(0.0..=1.0, shadow, Message::ConceptShadow)
                .step(0.05_f32)
                .style(look.slider())
        ]
        .spacing(6),
        button(labelled(
            '\u{E74E}',
            l.t("Guardar como cursor", "Save as a pointer")
        ))
        .padding([9, 14])
        .style(look.plain())
        .on_press(Message::ConceptSave),
    ]
    .spacing(18)
    .max_width(380);
    let words = l.t("Una idea para más adelante: cursores dibujados con unos pocos números. No pretenden competir con los packs que ya existen.", "An idea for later: pointers drawn from a few numbers. They do not try to compete with the packs that already exist.");
    page(
        column![
            heading(app, l.t("Conceptos", "Concepts"), None, space()),
            help(app, words),
            tools(app)
        ],
        row![picture, controls]
            .spacing(28)
            .wrap()
            .vertical_spacing(20),
    )
}
