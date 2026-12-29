//! The rail on the left. Folded, it only keeps its signs and tells their names when they are pointed at.

use iced::widget::{Column, column, container, image, row, rule, space, tooltip};
use iced::{Center, Fill};

use super::focus::button;
use super::{Piece, SIDE_BAR, SLIM, hint, labelled, sign, title, txt};
use crate::{App, Message, Page, art};

pub fn bar(app: &App) -> Piece<'_> {
    let l = app.lang;
    let slim = app.compact();
    let mark = image(art::punterola()).width(28).height(28);
    let head: Piece = if slim {
        column![mark, fold(app)]
            .spacing(8)
            .width(Fill)
            .align_x(Center)
            .into()
    } else {
        row![
            mark,
            title(app, "Punterola", 15),
            space::horizontal(),
            fold(app)
        ]
        .spacing(9)
        .align_y(Center)
        .into()
    };
    let head = container(head)
        .width(Fill)
        .padding(if slim { [5, 0] } else { [5, 7] });
    let mut body = column![head, space().height(8)];
    if app.has_collection() {
        body = body.push(page(
            app,
            '\u{E80A}',
            l.t("Cursores", "Cursors"),
            Page::Gallery,
        ));
    }
    body = body.push(page(
        app,
        '\u{E8F1}',
        l.t("Mis packs", "My packs"),
        Page::Library,
    ));
    // With the packs inside, a list of links would only send people to look for files.
    if !app.has_collection() {
        body = body.push(page(
            app,
            '\u{E774}',
            l.t("Descubrir", "Discover"),
            Page::Catalogue,
        ));
    }
    let body = body
        .push(page(
            app,
            '\u{E81C}',
            l.t("Historial", "History"),
            Page::History,
        ))
        .push(space::vertical())
        .push(bring(app))
        .push(space().height(6))
        .push(page(
            app,
            '\u{E713}',
            l.t("Ajustes", "Settings"),
            Page::Settings,
        ))
        .spacing(3);
    container(body)
        .width(if slim { SLIM } else { SIDE_BAR })
        .height(Fill)
        .into()
}

fn page<'a>(app: &App, code: char, words: &'a str, page: Page) -> Piece<'a> {
    // The pages that open from another one light the sign of that one.
    let on = match app.page {
        Page::Pack if app.from_gallery => Page::Gallery,
        Page::Pack => Page::Library,
        Page::Concept => Page::Settings,
        other => other,
    } == page;
    let say = Message::Go(page);
    if app.compact() {
        let face = button(container(sign(code, 17)).center_x(Fill))
            .width(Fill)
            .padding([11, 0])
            .style(app.look.choice(on))
            .on_press(say);
        return hint(app, face, words, tooltip::Position::Right);
    }
    button(labelled(app, code, words))
        .width(Fill)
        .padding([10, 12])
        .style(app.look.choice(on))
        .on_press(say)
        .into()
}

/// The sign of a side bar, which is not among the letters of the icons.
fn fold<'a>(app: &App) -> Piece<'a> {
    let (l, look) = (app.lang, app.look);
    let sign = container(row![
        space().width(4),
        rule::vertical(1).style(move |_| rule::Style {
            color: look.muted,
            radius: 0.0.into(),
            fill_mode: rule::FillMode::Full,
            snap: true,
        })
    ])
    .width(16)
    .height(13)
    .style(move |_| container::Style {
        border: iced::border::rounded(3).width(1).color(look.muted),
        ..container::Style::default()
    });
    let words = if app.compact() {
        l.t("Desplegar · Ctrl+B", "Unfold · Ctrl+B")
    } else {
        l.t("Plegar · Ctrl+B", "Fold · Ctrl+B")
    };
    let face = button(sign)
        .padding([8, 7])
        .style(look.choice(false))
        .on_press(Message::Fold);
    hint(app, face, words, tooltip::Position::Right)
}

/// The way in for a pack: a file, or a folder that was already opened.
fn bring(app: &App) -> Piece<'_> {
    let (l, look) = (app.lang, app.look);
    let free = |say: Message| (!app.busy).then_some(say);
    if app.compact() {
        let face = button(container(sign('\u{E8B5}', 17)).center_x(Fill))
            .width(Fill)
            .padding([11, 0])
            .style(look.plain())
            .on_press_maybe(free(Message::PickFile));
        let words = l.t("Añadir un pack · Ctrl+O", "Add a pack · Ctrl+O");
        return hint(app, face, words, tooltip::Position::Right);
    }
    let words = l.t("Suelta un pack o elígelo", "Drop a pack or choose it");
    let file = button(
        column![sign('\u{E8B5}', 17), txt(app, words).size(12)]
            .spacing(9)
            .width(Fill)
            .align_x(Center),
    )
    .width(Fill)
    .padding(iced::padding::all(8).top(14))
    .style(look.choice(false))
    .on_press_maybe(free(Message::PickFile));
    let folder = button(txt(app, l.t("o una carpeta", "or a folder")).size(12))
        .padding(iced::padding::all(4).bottom(10))
        .style(look.link())
        .on_press_maybe(free(Message::PickFolder));
    container(Column::new().push(file).push(folder).align_x(Center))
        .style(look.card())
        .into()
}
