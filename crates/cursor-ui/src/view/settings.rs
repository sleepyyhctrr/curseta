//! How it looks, the language and whose it is.

use iced::border::{self, Radius};
use iced::widget::{Row, column, container, image, row, space, text, tooltip};
use iced::{Center, Fill};

use super::focus::button;
use super::{Piece, action, dot, heading, help, hint, segments_maybe, sheet, title, txt};
use crate::look::Look;
use crate::{Accent, App, Lang, Message, Page, Surface, art};

pub fn page(app: &App) -> Piece<'_> {
    let l = app.lang;
    let group = |name: &'static str, piece: Piece<'static>| {
        column![title(app, name, 14), piece].spacing(10)
    };
    let themes = Surface::ALL.map(|surface| theme(app, surface));
    let accents = Accent::ALL.map(|accent| {
        let name = match accent {
            Accent::Cyan => l.t("Cian de Punterola", "Punterola Cyan"),
            Accent::Monochrome => l.t("Monocromo", "Monochrome"),
            Accent::Blue => l.t("Azul", "Blue"),
            Accent::Emerald => l.t("Esmeralda", "Emerald"),
            Accent::Amber => l.t("Ámbar", "Amber"),
            Accent::Coral => l.t("Coral", "Coral"),
            Accent::Violet => l.t("Violeta", "Violet"),
            Accent::Red => l.t("Rojo", "Red"),
        };
        let circle = dot(
            app,
            accent.colour(app.look.dark()),
            app.accent == accent,
            Message::Accent(accent),
        );
        hint(app, circle, name, tooltip::Position::Top)
    });
    let language = container(
        Row::with_children(Lang::ALL.into_iter().map(|option| {
            button(
                text(option.native_name())
                    .size(12)
                    .font(art::text_font_for(option)),
            )
            .padding([6, 11])
            .style(app.look.choice(option == l))
            .on_press(Message::Language(option))
            .into()
        }))
        .spacing(2)
        .wrap(),
    )
    .padding(3)
    .style(app.look.groove())
    .into();
    let concept = row![
        help(
            app,
            l.t(
                "Dibuja un cursor sencillo y guárdalo.",
                "Draw a simple pointer and save it."
            )
        ),
        action(app, '\u{E790}', l.t("Conceptos", "Concepts")).on_press(Message::Go(Page::Concept)),
    ]
    .spacing(14)
    .align_y(Center);
    let family = row![
        image(art::nirela()).width(36).height(36),
        column![
            title(
                app,
                l.t("Hecho con calma por Nirela", "Built with care by Nirela"),
                13
            ),
            help(
                app,
                l.t(
                    "Hermana de Cromaleta. Sin cuenta, sin telemetría y sin nada en segundo plano.",
                    "Sister of Cromaleta. No account, no telemetry and nothing left running."
                )
            )
        ]
        .spacing(2),
    ]
    .spacing(12)
    .align_y(Center);
    let licences = button(txt(app, l.t("Copiar licencias de Rust", "Copy Rust licences")).size(12))
        .padding([6, 8])
        .style(app.look.choice(false))
        .on_press(Message::CopyLicences);
    let about = column![family, licences].spacing(6);
    let pointer: Option<Piece> = if cfg!(windows) {
        #[cfg(windows)]
        {
            Some(
                column![action(
                    app,
                    '\u{E7F4}',
                    l.t(
                        "Puntero del mouse en Accesibilidad",
                        "Mouse pointer accessibility settings",
                    ),
                )
                .on_press(Message::MouseAccessibility),
                txt(app, l.t(
                    "Cambiar el tamaño o el color en Windows puede sustituir el pack en uso.",
                    "Changing the pointer size or colour in Windows can replace the active pack.",
                )).size(12).color(app.look.muted)]
                .spacing(6)
                .into(),
            )
        }
        #[cfg(not(windows))]
        {
            None
        }
    } else {
        app.cursor_size.as_ref().map(|(_, size)| {
            let current = size.as_deref().and_then(|s| s.parse().ok()).unwrap_or(0);
            let value = match size {
                Some(size) => format!("{size} px"),
                None => l.t("Del sistema", "System default").to_owned(),
            };
            let choices = segments_maybe(
                app,
                current,
                [("24", 24), ("32", 32), ("48", 48), ("64", 64)],
                |size| app.reach.can_wear().then_some(Message::CursorSize(size)),
            );
            let muted = |words| txt(app, words).size(12).color(app.look.muted);
            let sizes = row![choices, txt(app, value).size(12).color(app.look.muted)]
                .align_y(Center)
                .spacing(12);
            let (reason, help) = app.reach.refusal(l).unzip();
            column![sizes]
                .push(reason.map(muted))
                .push(help.map(muted))
                .spacing(6)
                .into()
        })
    };
    let body = column![
        group(
            l.t("Tema", "Theme"),
            Row::with_children(themes).spacing(6).wrap().into()
        ),
        group(
            l.t("Color de acento", "Accent colour"),
            Row::with_children(accents).spacing(6).into()
        ),
        group(l.t("Idioma", "Language"), language),
    ]
    .push(pointer.map(|piece| group(l.t("Tamaño del cursor", "Pointer size"), piece)))
    .push(group(l.t("Para trastear", "To play with"), concept.into()))
    .push(container(about).padding(iced::padding::top(6)))
    .spacing(24);
    sheet(
        app,
        column![heading(app, l.t("Ajustes", "Settings"), None, None)],
        body,
    )
}

/// A theme as a very small window of Punterola, in its colours and with the accent of now.
fn theme<'a>(app: &App, surface: Surface) -> Piece<'a> {
    let l = app.lang;
    let name = match surface {
        Surface::System => l.t("Sistema", "System"),
        Surface::Carbon => l.t("Carbón", "Carbon"),
        Surface::Alabaster => l.t("Alabastro", "Alabaster"),
        Surface::Sand => l.t("Arena Nirela", "Nirela Sand"),
        Surface::Indigo => l.t("Noche Índigo", "Indigo Night"),
        Surface::Forest => l.t("Bosque", "Forest"),
    };
    let look = |surface| Look::of(surface, app.accent, false);
    let sample: Piece = if surface == Surface::System {
        row![
            window(look(Surface::Alabaster), 50.0, border::left(8)),
            window(look(Surface::Carbon), 50.0, border::right(8)),
        ]
        .into()
    } else {
        window(look(surface), 100.0, border::radius(8))
    };
    button(
        column![sample, txt(app, name).size(12)]
            .spacing(7)
            .align_x(Center),
    )
    .padding(iced::padding::all(6).bottom(8))
    .style(app.look.tile(app.surface == surface))
    .on_press(Message::Theme(surface))
    .into()
}

fn window<'a>(look: Look, width: f32, corners: Radius) -> Piece<'a> {
    let bar = |colour, width: f32, height: f32| {
        container(space().width(width).height(height)).style(look.block(colour, height / 2.0))
    };
    let page = column![
        bar(look.text, 20.0, 4.0),
        bar(look.quiet, 13.0, 3.0),
        space::vertical(),
        container(bar(look.accent, 14.0, 7.0)).align_right(Fill),
    ]
    .spacing(4);
    let page = container(page)
        .padding(6)
        .width(Fill)
        .height(Fill)
        .style(look.block(look.canvas, 5.0));
    let side = column![
        bar(look.accent, 6.0, 4.0),
        bar(look.line, 6.0, 4.0),
        bar(look.line, 6.0, 4.0)
    ]
    .spacing(4)
    .padding(iced::padding::top(2));
    container(row![side, page].spacing(5))
        .padding(5)
        .width(width)
        .height(62)
        .style(move |_| container::Style {
            background: Some(look.rail.into()),
            border: iced::border::rounded(corners).width(1).color(look.line),
            ..container::Style::default()
        })
        .into()
}
