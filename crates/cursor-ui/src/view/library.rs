//! Every pack of the user.

use cursor_core::Role;
use cursor_core::library::Installed;
use iced::widget::{Row, column, container, grid, image, row, space};
use iced::{Center, Fill, Shrink};

use super::focus::button;
use super::{GAP, PACK, Piece, action, empty, heading, search, sheet, short, sign, txt};
use crate::{App, Message, Page};

pub fn page(app: &App) -> Piece<'_> {
    let l = app.lang;
    if app.packs.is_empty() {
        let get = if app.has_collection() {
            action(
                app,
                '\u{E80A}',
                l.t("Ver cursores incluidos", "Browse included cursors"),
            )
            .on_press(Message::Go(Page::Gallery))
        } else {
            action(app, '\u{E774}', l.t("Descubrir packs", "Discover packs"))
                .on_press(Message::Go(Page::Catalogue))
        };
        return empty(
            app,
            &[Role::Wait, Role::Arrow, Role::Hand],
            l.t("Trae tu primer pack", "Bring your first pack"),
            l.t(
                "Suelta aquí el .zip o .tar tal como lo descargaste.",
                "Drop the .zip or .tar here just as you downloaded it.",
            ),
            Some(get.into()),
        );
    }
    let find = search(app, l.t("Buscar", "Search"), &app.search, Message::Search);
    let head = column![heading(
        app,
        l.t("Mis packs", "My packs"),
        Some(app.packs.len()),
        Some(find)
    )];
    let seen = app.seen();
    if seen.is_empty() {
        let none = empty(
            app,
            &[Role::Help],
            l.t("Ningún pack se llama así", "No pack has that name"),
            l.t(
                "Prueba con el autor o con menos letras.",
                "Try its author, or fewer letters.",
            ),
            None,
        );
        return column![head.padding([18.0, super::MARGIN]), none].into();
    }
    let tiles = seen
        .into_iter()
        .filter_map(|i| Some(tile(app, i, app.packs.get(i)?)));
    let tiles = grid(tiles)
        .columns(app.columns(PACK, GAP))
        .spacing(GAP)
        .height(Shrink);
    sheet(app, head, tiles)
}

fn tile<'a>(app: &'a App, i: usize, pack: &'a Installed) -> Piece<'a> {
    let (l, look) = (app.lang, app.look);
    let faces = app.faces.get(i).into_iter().flatten().map(|handle| {
        container(image(handle.clone()).width(34).height(34))
            .center_x(Fill)
            .into()
    });
    let stage = container(Row::with_children(faces).align_y(Center))
        .center_y(88)
        .padding([0, 8])
        .width(Fill)
        .style(look.stage(8.0));
    let worn = Some(&pack.folder) == app.worn.as_ref();
    // Only what is known. An author that is missing is told in the inspector, where there is something to do about it.
    let below: Piece = if worn {
        row![
            sign('\u{E73E}', 11),
            txt(app, l.t("En uso", "In use")).size(12)
        ]
        .spacing(5)
        .align_y(Center)
        .into()
    } else if let Some(author) = &pack.info.author {
        txt(app, short(author, 28))
            .size(12)
            .color(look.quiet)
            .into()
    } else {
        space().into()
    };
    let below = container(below).style(move |_| container::Style {
        text_color: Some(look.accent),
        ..container::Style::default()
    });
    let words = column![
        txt(app, short(&pack.info.name, 46))
            .size(13)
            .align_x(Center)
            .width(Fill),
        below
    ]
    .spacing(3)
    .align_x(Center);
    button(column![stage, words].spacing(9).align_x(Center))
        .padding(iced::padding::all(8).bottom(11))
        .width(Fill)
        .style(look.tile(app.selected == Some(i)))
        .on_press(Message::Select(i))
        .into()
}
