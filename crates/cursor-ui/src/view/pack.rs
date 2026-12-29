//! The 17 pointers of one pack, to look at them or to try them.

use cursor_core::Role;
use iced::mouse::Interaction;
use iced::widget::image::Handle;
use iced::widget::{
    column, container, grid, image, mouse_area, row, space, stack, toggler, tooltip,
};
use iced::{Center, Color, Fill, Shrink, color};

use super::animation::{Fit, preview};
use super::focus::button;
use super::{GAP, MARGIN, POINTER, Piece, font, help, hint, labelled, segments, sheet, txt};
use crate::picture::{Backdrop, SIDE};
use crate::{App, Message, Page};

pub fn back<'a>(app: &App, words: &'a str, page: Page) -> Piece<'a> {
    button(labelled(app, '\u{E76B}', words))
        .padding(iced::padding::all(9).left(2).right(12))
        .style(app.look.choice(false))
        .on_press(Message::Go(page))
        .into()
}

pub fn page(app: &App) -> Piece<'_> {
    let (l, look) = (app.lang, app.look);
    // The name is in the inspector, at the side. Here it would be the same twice.
    let (back_words, back_page) = if app.from_gallery {
        (l.t("Cursores", "Cursors"), Page::Gallery)
    } else {
        (l.t("Mis packs", "My packs"), Page::Library)
    };
    let head = row![
        back(app, back_words, back_page),
        space::horizontal(),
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
    .height(38)
    .align_y(Center);
    if app.trying {
        let words = help(
            app,
            l.t(
                "Mueve la mano por aquí. Aún no se cambia nada.",
                "Move around in here. Nothing is changed yet.",
            ),
        );
        let tools = row![sizes(app), words].spacing(14).align_y(Center);
        return column![head, tools, rehearsal(app)]
            .spacing(12)
            .padding([18.0, MARGIN])
            .into();
    }
    let moving = app.animating();
    let tiles = Role::ALL.into_iter().map(|role| {
        let picture: Piece = match app.shown.get(&role) {
            Some(picture) => preview(
                picture,
                role,
                moving == Some(role) && !(app.role == Some(role) && app.inspects()),
                SIDE as f32,
                Fit::Tile,
            ),
            None => container(
                txt(app, l.t("El del sistema", "From the system"))
                    .size(12)
                    .color(look.quiet),
            )
            .center(SIDE as f32)
            .into(),
        };
        let on = app.role == Some(role);
        let tile = button(
            column![picture, txt(app, l.role(role)).size(12).color(look.muted)]
                .spacing(7)
                .align_x(Center)
                .width(Fill),
        )
        .padding(iced::padding::all(6).bottom(9))
        .width(Fill)
        .style(look.tile(on))
        .on_press(Message::Role((!on).then_some(role)));
        mouse_area(tile)
            .on_enter(Message::Over(role, true))
            .on_exit(Message::Over(role, false))
            .into()
    });
    sheet(
        app,
        column![head, tools(app)],
        grid(tiles)
            .columns(app.columns(POINTER, GAP))
            .spacing(GAP)
            .height(Shrink),
    )
}

/// How the pointers are looked at: what is behind them, their size and where they click.
pub fn tools(app: &App) -> Piece<'_> {
    let l = app.lang;
    let look = app.look;
    let backs = [
        (Backdrop::Dark, l.t("Fondo oscuro", "Dark background")),
        (Backdrop::Light, l.t("Fondo claro", "Light background")),
        (Backdrop::Checker, l.t("Cuadrícula", "Checker")),
    ]
    .map(|(backdrop, words)| {
        let sample = image(sample(backdrop)).width(18).height(18);
        let face = button(sample)
            .padding([5, 7])
            .style(look.choice(app.backdrop == backdrop))
            .on_press(Message::Backdrop(backdrop));
        hint(app, face, words, tooltip::Position::Bottom)
    });
    row![
        container(iced::widget::Row::with_children(backs).spacing(2))
            .padding(3)
            .style(look.groove()),
        sizes(app),
        super::focus::control(
            toggler(app.hotspot)
                .label(l.t("Punto de clic", "Click point"))
                .font(font(app))
                .text_size(12)
                .size(17)
                .spacing(8)
                .style(look.toggle())
                .on_toggle(Message::Hotspot),
            move |key, repeat| {
                super::focus::activate(key, repeat, &Message::Hotspot(!app.hotspot))
            }
        ),
    ]
    .spacing(12)
    .align_y(Center)
    .into()
}

/// A small round piece of a backdrop.
fn sample(backdrop: Backdrop) -> Handle {
    use std::sync::OnceLock;
    static KEPT: [OnceLock<Handle>; 3] = [const { OnceLock::new() }; 3];
    KEPT[backdrop as usize]
        .get_or_init(|| backdrop.sample())
        .clone()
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
            .on_exit(Message::Left(role))
            .into()
    };
    let fill = |back: Color| {
        move |_: &iced::Theme| container::Style {
            background: Some(back.into()),
            ..container::Style::default()
        }
    };
    let words = |words: &'static str, colour: Color| -> Piece<'static> {
        txt(app, words).size(14).color(colour).into()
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
            spot(
                l.t_key("zone.Busy", "Ocupado", "Busy"),
                Role::Wait,
                color!(0x47606E),
                light,
            ),
            spot(
                l.t_key("zone.Working", "Trabajando", "Working"),
                Role::AppStarting,
                color!(0x68805F),
                light,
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
    let role = if app.shown.contains_key(&app.zone) {
        app.zone
    } else {
        Role::Arrow
    };
    let picture = app.place.zip(app.shown.get(&role)).map(|(at, picture)| {
        preview(
            picture,
            role,
            app.animating() == Some(role),
            app.side as f32,
            Fit::Loose(at),
        )
    });
    let layers = stack![places]
        .push(picture)
        .width(Fill)
        .height(Fill)
        .clip(true);
    mouse_area(layers)
        .on_move(|at| Message::Moved(Some(at)))
        .on_exit(Message::Moved(None))
        .interaction(Interaction::Hidden)
        .into()
}
