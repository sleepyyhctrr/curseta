//! Packs that others made, and where they are.

use cursor_core::Role;
use cursor_core::catalogue::{Known, Style};
use iced::widget::{column, row, space, text, toggler};
use iced::{Center, Fill};

use super::focus::button;
use super::{GAP, Piece, empty, heading, help, search, segments, sheet, short, sign, title};
use crate::{App, Message};

/// The least width of a row.
const ROW: f32 = 400.0;

pub fn page(app: &App) -> Piece<'_> {
    let l = app.lang;
    let found = app.found();
    let find = search(app, l.t("Buscar", "Search"), &app.wanted, Message::Wanted);
    let styles = segments(
        app,
        app.style,
        [
            (l.t("Todos", "All"), None),
            (l.t("Sencillos", "Minimal"), Some(Style::Minimal)),
            (l.t("Clásicos", "Classic"), Some(Style::Classic)),
            (l.t("De colores", "Colourful"), Some(Style::Colourful)),
            (l.t("Píxel", "Pixel"), Some(Style::Pixel)),
            (l.t("Divertidos", "Playful"), Some(Style::Playful)),
        ],
        Message::Style,
    );
    let ready = super::focus::control(
        toggler(app.ready)
            .label(l.t("Listos para Windows", "Ready for Windows"))
            .text_size(12)
            .size(17)
            .spacing(8)
            .style(app.look.toggle())
            .on_toggle(Message::Ready),
        move |key, repeat| super::focus::activate(key, repeat, &Message::Ready(!app.ready)),
    );
    let head = column![
        heading(
            app,
            l.t("Descubrir", "Discover"),
            Some(found.len()),
            Some(find)
        ),
        help(
            app,
            l.t(
                "Son de sus autores: descárgalos en su página y suéltalos en esta ventana.",
                "They belong to their authors: get them from their page and drop them on this window."
            )
        ),
        row![styles, space::horizontal(), ready]
            .spacing(12)
            .align_y(Center),
    ];
    if found.is_empty() {
        let none = empty(
            app,
            &[Role::Help],
            l.t("Nada por aquí", "Nothing around here"),
            l.t(
                "Prueba con otro estilo o con menos letras.",
                "Try another style, or fewer letters.",
            ),
            None,
        );
        return column![head.spacing(12).padding([18.0, super::MARGIN]), none].into();
    }
    // Neighbours are equally tall, so that a note leaves no hole beside it. The notes of the catalogue fit in one line.
    let columns = app.columns(ROW, GAP);
    let rows = found.chunks(columns).map(|some| {
        let tall = if some.iter().any(|k| k.note.is_some()) {
            74
        } else {
            56
        };
        let gaps = (some.len()..columns).map(|_| space::horizontal().into());
        row(some.iter().map(|k| known(app, k)).chain(gaps))
            .height(tall)
            .spacing(GAP)
            .into()
    });
    sheet(app, head, column(rows).spacing(GAP))
}

/// The whole row opens the page of its author.
fn known<'a>(app: &App, pack: &'a Known) -> Piece<'a> {
    let (l, look) = (app.lang, app.look);
    let licence = pack
        .license
        .as_deref()
        .unwrap_or_else(|| l.t("licencia sin comprobar", "licence not checked"));
    let below = format!("{} · {licence}", short(&pack.author, 24));
    let words = column![
        title(short(&pack.name, 34), 13),
        text(below).size(12).color(look.quiet)
    ]
    .push(
        pack.note
            .as_ref()
            .map(|note| text(l.t(&note.es, &note.en)).size(12).color(look.muted)),
    )
    .spacing(2)
    .width(Fill);
    let ready = pack
        .windows
        .then(|| text("Windows").size(12).color(look.muted));
    button(
        row![words]
            .push(ready)
            .push(sign('\u{E8A7}', 14).color(look.quiet))
            .height(Fill)
            .spacing(12)
            .align_y(Center),
    )
    .width(Fill)
    .height(Fill)
    .padding([9, 14])
    .style(look.row())
    .on_press(Message::Open(pack.page.clone()))
    .into()
}
