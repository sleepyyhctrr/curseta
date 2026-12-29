//! The window, with the parts of the family: a rail with its pages, islands on it, segmented controls, and one coloured
//! button at the end of the inspector. Each page has its own file, and what they share is here.

mod animation;
mod catalogue;
mod concept;
mod fit;
pub(crate) mod focus;
mod gallery;
mod history;
mod inspector;
mod library;
mod pack;
mod settings;
mod side;

use cursor_core::Role;
use cursor_core::catalogue::Style;
use iced::widget::{
    Column, Row, column, container, image, opaque, row, scrollable, space, stack, text, text_input,
    tooltip,
};
use iced::{Center, Element, Fill, Font, font};

use crate::{App, Message, Page, art};

use focus::{Button, button};

type Piece<'a> = Element<'a, Message>;

const ICONS: Font = Font::with_name("Cromaleta Icons");

pub(crate) const SIDE_BAR: f32 = 186.0;
pub(crate) const SLIM: f32 = 44.0;
pub(crate) const INSPECTOR: f32 = 284.0;
pub(crate) const MARGIN: f32 = 22.0;
pub(crate) const GAP: f32 = 8.0;
/// The least width of a pack and of a pointer.
pub(crate) const PACK: f32 = 200.0;
pub(crate) const POINTER: f32 = 124.0;

fn font(app: &App) -> Font {
    art::text_font_for(app.lang)
}
fn txt<'a>(app: &App, words: impl text::IntoFragment<'a>) -> text::Text<'a> {
    text(words).font(font(app))
}
fn title<'a>(app: &App, words: impl text::IntoFragment<'a>, size: u32) -> text::Text<'a> {
    text(words).size(size).font(Font {
        weight: font::Weight::Semibold,
        ..font(app)
    })
}
/// The same signs as Cromaleta, by their place in Segoe Fluent Icons.
fn sign<'a>(code: char, size: u32) -> text::Text<'a> {
    text(code).size(size).font(ICONS).line_height(1.0)
}
fn labelled<'a>(app: &App, code: char, words: &'a str) -> Row<'a, Message> {
    row![sign(code, 15), txt(app, words).size(13)]
        .spacing(9)
        .align_y(Center)
}
/// A quiet button with a sign and its words.
fn action<'a>(app: &App, code: char, words: &'a str) -> Button<'a> {
    button(labelled(app, code, words))
        .padding([8, 13])
        .style(app.look.plain())
}
fn hint<'a>(
    app: &App,
    piece: impl Into<Piece<'a>>,
    words: impl text::IntoFragment<'a>,
    at: tooltip::Position,
) -> Piece<'a> {
    focus::hinted(
        tooltip(
            piece,
            container(txt(app, words).size(12))
                .padding([6, 10])
                .style(app.look.card()),
            at,
        )
        .gap(6),
    )
}
/// With an ellipsis when it is too long, because a name cut in the middle looks like a mistake.
fn short(words: &str, most: usize) -> String {
    if words.chars().count() <= most {
        return words.to_owned();
    }
    let kept: String = words.chars().take(most - 1).collect();
    format!("{}…", kept.trim_end())
}

pub fn view(app: &App) -> Piece<'_> {
    let look = app.look;
    let middle = match app.page {
        Page::Gallery => gallery::page(app),
        Page::Library => library::page(app),
        Page::Pack => pack::page(app),
        Page::Catalogue => catalogue::page(app),
        Page::History => history::page(app),
        Page::Concept => concept::page(app),
        Page::Settings => settings::page(app),
    };
    let centre = Column::new()
        .push(container(middle).width(Fill).height(Fill))
        .push(notice(app));
    let window = row![
        side::bar(app),
        container(centre)
            .width(Fill)
            .height(Fill)
            .style(look.island(look.canvas))
    ]
    .push(app.inspects().then(|| inspector::panel(app)).flatten())
    .spacing(10)
    .padding(10)
    .height(Fill);
    stack![window].push(app.hover.then(|| landing(app))).into()
}

/// What just happened, at the foot of the page.
fn notice(app: &App) -> Option<Piece<'_>> {
    let (l, look) = (app.lang, app.look);
    let (line, bad) = match &app.notice {
        _ if app.busy => {
            let words = txt(app, l.t("Abriendo el pack…", "Opening the pack…")).size(13);
            (row![container(words).padding([5, 0])], false)
        }
        Some(notice) => {
            let back = notice.back.as_ref().map(|_| {
                action(app, '\u{E7A7}', l.t("Deshacer", "Undo"))
                    .padding([6, 11])
                    .on_press(Message::Back)
            });
            let close = button(sign('\u{E711}', 13))
                .padding(8)
                .style(look.choice(false))
                .on_press(Message::Quiet);
            let words = txt(app, &notice.words).size(13).width(Fill);
            (row![words].push(back).push(close), notice.bad)
        }
        None => return None,
    };
    Some(
        container(
            container(line.spacing(8).align_y(Center))
                .padding([6, 12])
                .width(Fill)
                .style(look.notice(bad)),
        )
        .padding(iced::Padding::from([12.0, MARGIN]).bottom(16))
        .into(),
    )
}

/// Over everything while a file is held above the window: wherever it falls, it is taken.
fn landing(app: &App) -> Piece<'_> {
    let (l, look) = (app.lang, app.look);
    let words = column![
        drawing(app, Role::Arrow, 72.0),
        space().height(6),
        title(app, l.t("Suéltalo donde quieras", "Drop it anywhere"), 22),
        help(
            app,
            l.t(
                "Se guarda una copia. Tu archivo no se toca.",
                "A copy is kept. Your file is not touched."
            )
        ),
    ]
    .spacing(8)
    .align_x(Center);
    let card = container(words).center(Fill).style(look.landing());
    opaque(container(card).padding(28).style(look.veil()))
}

/// One of our own pointers, in the colour of the accent.
fn drawing<'a>(app: &App, role: Role, side: f32) -> Piece<'a> {
    match app.company.get(&role) {
        Some(handle) => image(handle.clone()).width(side).height(side).into(),
        None => space().width(side).height(side).into(),
    }
}

/// A place with nothing yet: a drawing, what goes there and, perhaps, how to begin.
fn empty<'a>(
    app: &App,
    roles: &[Role],
    name: &'a str,
    words: &'a str,
    tools: Option<Piece<'a>>,
) -> Piece<'a> {
    let drawings = roles.iter().map(|role| drawing(app, *role, 52.0));
    let body = column![
        Row::with_children(drawings).spacing(22),
        space().height(10),
        title(app, name, 20),
        help(app, words).align_x(Center),
    ]
    .push(tools.map(|t| container(t).padding(iced::padding::top(10))))
    .spacing(8)
    .max_width(420)
    .align_x(Center);
    container(body).center(Fill).padding(20).into()
}

fn heading<'a>(
    app: &App,
    name: &'a str,
    count: Option<usize>,
    tools: Option<Piece<'a>>,
) -> Piece<'a> {
    row![title(app, name, 24)]
        .push(count.map(|n| txt(app, n.to_string()).size(13).color(app.look.quiet)))
        .push(space::horizontal())
        .push(tools)
        .spacing(10)
        .height(38)
        .align_y(Center)
        .into()
}
fn sheet<'a>(app: &App, head: Column<'a, Message>, body: impl Into<Piece<'a>>) -> Piece<'a> {
    let bar = scrollable::Scrollbar::new().width(6).scroller_width(6);
    let body = scrollable(container(body).padding(iced::padding::bottom(18)))
        .id("sheet")
        .direction(scrollable::Direction::Vertical(bar.spacing(6)))
        .width(Fill)
        .height(Fill)
        .style(app.look.scroll());
    column![head.spacing(12), body]
        .spacing(16)
        .padding(iced::Padding::from([18.0, MARGIN]).bottom(0))
        .into()
}
fn help<'a>(app: &App, words: &'a str) -> text::Text<'a> {
    txt(app, words).size(13).color(app.look.muted)
}
fn search<'a>(
    app: &App,
    words: &str,
    value: &str,
    say: impl Fn(String) -> Message + 'a,
) -> Piece<'a> {
    let input = text_input(words, value)
        .id(crate::SEARCH)
        .font(font(app))
        .on_input(say)
        .size(13)
        .padding(iced::padding::all(9).left(36))
        .style(app.look.input());
    let glass = container(sign('\u{E721}', 14).color(app.look.quiet))
        .padding(iced::padding::left(12).top(11));
    container(stack![input, glass]).width(240).into()
}

/// One of several, in a groove.
fn segments<'a, T: Copy + PartialEq>(
    app: &App,
    chosen: T,
    all: impl IntoIterator<Item = (&'a str, T)>,
    say: impl Fn(T) -> Message,
) -> Piece<'a> {
    segments_maybe(app, chosen, all, |value| Some(say(value)))
}
/// The same, but what says nothing cannot be pressed.
fn segments_maybe<'a, T: Copy + PartialEq>(
    app: &App,
    chosen: T,
    all: impl IntoIterator<Item = (&'a str, T)>,
    say: impl Fn(T) -> Option<Message>,
) -> Piece<'a> {
    let look = app.look;
    let all = all.into_iter().map(|(words, value)| {
        let message = say(value);
        let quiet = message.is_none().then_some(look.quiet);
        button(txt(app, words).size(12).color_maybe(quiet))
            .padding([6, 12])
            .style(look.choice(value == chosen))
            .on_press_maybe(message)
            .into()
    });
    container(Row::with_children(all).spacing(2))
        .padding(3)
        .style(look.groove())
        .into()
}

/// A circle of colour to choose.
fn dot<'a>(app: &App, colour: iced::Color, on: bool, say: Message) -> Button<'a> {
    let circle = container(space().width(22).height(22)).style(app.look.block(colour, 11.0));
    button(circle)
        .padding(4)
        .style(app.look.ring(on))
        .on_press(say)
}

fn style_segments<'a>(
    app: &App,
    chosen: Option<Style>,
    say: impl Fn(Option<Style>) -> Message,
) -> Piece<'a> {
    let l = app.lang;
    segments(
        app,
        chosen,
        [
            (l.t("Todos", "All"), None),
            (l.t("Sencillos", "Minimal"), Some(Style::Minimal)),
            (l.t("Clásicos", "Classic"), Some(Style::Classic)),
            (l.t("De colores", "Colourful"), Some(Style::Colourful)),
            (l.t("Píxel", "Pixel"), Some(Style::Pixel)),
            (l.t("Divertidos", "Playful"), Some(Style::Playful)),
        ],
        say,
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_long_name_ends_in_an_ellipsis() {
        assert_eq!(super::short("Bibata", 6), "Bibata");
        assert_eq!(super::short("Año nuevo", 5), "Año…");
    }
}
