//! The gallery of included cursor packs, ready to apply in one click.

use cursor_core::Role;
use iced::widget::{Row, column, container, image, row, space, tooltip};
use iced::{Center, Color, ContentFit, Fill};

use super::animation::try_on;
use super::fit::line;
use super::focus::button;
use super::{
    Piece, action, empty, font, heading, hint, search, sheet, short, sign, style_segments, title,
    txt,
};
use crate::{App, Message};

/// The least width of a family card. Gives 3 columns at 1240 px and 2 columns at 900 px.
const CARD: f32 = 270.0;
const GAP: f32 = 12.0;

pub fn page(app: &App) -> Piece<'_> {
    let l = app.lang;
    let found = app.gallery_found();
    let find = search(
        app,
        l.t("Buscar", "Search"),
        &app.gallery_wanted,
        Message::GalleryWanted,
    );
    let styles = style_segments(app, app.gallery_style, Message::GalleryStyle);
    let head = column![
        heading(
            app,
            l.t("Cursores", "Cursors"),
            Some(found.len()),
            Some(find),
        ),
        styles,
        status(app),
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
    let columns = app.columns(CARD, GAP);
    let rows = found.chunks(columns).map(|chunk| {
        let gaps = (chunk.len()..columns).map(|_| space::horizontal().into());
        row(chunk.iter().filter_map(|&i| card(app, i)).chain(gaps))
            .spacing(GAP)
            .into()
    });
    sheet(app, head, column(rows).spacing(GAP))
}

fn status(app: &App) -> Piece<'_> {
    let l = app.lang;
    let unfinished = app.unfinished();
    let (main, second) = if unfinished.is_some() {
        (
            l.t("Un cambio quedó a medias.", "A change was left halfway.")
                .to_owned(),
            None,
        )
    } else if let Some((reason, help)) = app.reach.refusal(l) {
        (reason.to_owned(), Some(help))
    } else if let Some(pack) = app.putting() {
        (
            l.t("Poniendo {pack}…", "Putting on {pack}…")
                .replace("{pack}", &pack.name()),
            None,
        )
    } else if let Some(pack) = app.worn_pack() {
        (
            l.t("Ahora llevas {pack}", "You are wearing {pack}")
                .replace("{pack}", &pack.info.name),
            app.reach.delay(l),
        )
    } else if app.can_go_home() {
        (
            l.t(
                "Otro programa ha cambiado tus cursores.",
                "Another program changed your pointers.",
            )
            .to_owned(),
            None,
        )
    } else {
        (
            l.t(
                "Elige uno con un clic. Podrás volver a tus cursores cuando quieras.",
                "Pick one in one click. You can return to yours anytime.",
            )
            .to_owned(),
            None,
        )
    };
    let arrow = unfinished
        .is_none()
        .then(|| app.worn_arrow.clone())
        .flatten()
        .map(|handle| image(handle).width(24).height(24));
    let words = column![line(main, 13, app.look.text, font(app))]
        .push(second.map(|line| txt(app, line).size(12).color(app.look.muted)))
        .spacing(2)
        .width(Fill);
    let restore = if unfinished.is_some() || app.blocked {
        let resumable = unfinished.filter(|change| !app.blocked && change.conflicts.is_empty());
        // With a conflict, or a record that cannot be read, the way out is in there.
        let (words, message) = match resumable {
            Some(change) => (
                l.t("Terminar de volver", "Finish going back"),
                Message::Undo(change.id),
            ),
            None => (
                l.t("Revisar en Historial", "Review in History"),
                Message::Go(crate::Page::History),
            ),
        };
        Some(action(app, '\u{E7A7}', words).on_press(message))
    } else if app.can_go_home() || app.putting().is_some() {
        Some(
            action(
                app,
                '\u{E7A7}',
                l.t("Volver a mis cursores", "Restore my cursors"),
            )
            .on_press_maybe(
                (app.putting().is_none() && app.can_go_home()).then_some(Message::Home),
            ),
        )
    } else {
        None
    };
    row![]
        .push(arrow)
        .push(words)
        .push(restore)
        .width(Fill)
        .height(38)
        .spacing(10)
        .align_y(Center)
        .into()
}

/// State of the primary "Usar" button on a gallery card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UseState {
    Ready,
    Applying,
    Disabled,
    InUse,
}

pub(crate) fn use_button(app: &App, state: UseState, family_idx: usize) -> Piece<'_> {
    let (l, look) = (app.lang, app.look);
    match state {
        UseState::InUse => container(
            row![
                sign('\u{E73E}', 13),
                title(app, l.t("En uso", "In use"), 13)
            ]
            .spacing(6)
            .align_y(Center),
        )
        .center_x(84)
        .center_y(32)
        .style(move |_| container::Style {
            text_color: Some(look.accent),
            ..container::Style::default()
        })
        .into(),
        UseState::Ready => button(container(title(app, l.t("Usar", "Use"), 13)).center(Fill))
            .width(84)
            .height(32)
            .padding(0)
            .style(look.soft())
            .on_press(Message::GalleryWear(family_idx))
            .into(),
        UseState::Applying => {
            button(container(title(app, l.t("Poniendo…", "Applying…"), 12)).center(Fill))
                .width(84)
                .height(32)
                .padding(0)
                .style(look.soft())
                .into()
        }
        UseState::Disabled => button(container(title(app, l.t("Usar", "Use"), 13)).center(Fill))
            .width(84)
            .height(32)
            .padding(0)
            .style(look.soft())
            .into(),
    }
}

fn card(app: &App, family_idx: usize) -> Option<Piece<'_>> {
    let (l, look) = (app.lang, app.look);
    let family = app.families.get(family_idx)?;
    let inc = app.included(*family.variants.get(family.chosen)?)?;
    let putting = app.putting().is_some_and(|pack| pack.id == inc.id);
    let worn = app.is_included_worn(inc) && !putting;

    let faces = app.gallery_pictures.get(&inc.id);
    let picture: Piece = match faces {
        Some(faces) => image(faces.strip.clone())
            .width(Fill)
            .height(Fill)
            .content_fit(ContentFit::Contain)
            .into(),
        None => space().width(Fill).height(Fill).into(),
    };
    let stage_face = container(picture)
        .center(Fill)
        .height(84)
        .padding([6, 10])
        .style(look.stage(8.0));
    // Regular Iced button: the eye button already offers the same action by keyboard.
    let stage = iced::widget::button(stage_face)
        .width(Fill)
        .padding(0)
        .style(move |_, status| iced::widget::button::Style {
            background: None,
            border: iced::border::rounded(8)
                .width(if matches!(status, iced::widget::button::Status::Hovered) {
                    1
                } else {
                    0
                })
                .color(look.accent),
            ..iced::widget::button::Style::default()
        })
        .on_press(Message::GalleryPreview(family_idx));
    let stage = try_on(stage, faces);

    let variant_label = (family.variants.len() > 1 && !inc.variant.is_empty())
        .then(|| txt(app, short(&inc.variant, 18)).size(12).color(look.quiet));
    let name_row = row![title(app, short(&family.name, 26), 14), space::horizontal()]
        .push(variant_label)
        .spacing(8)
        .align_y(Center);

    let swatches: Option<Piece> = (family.variants.len() > 1).then(|| {
        let circles = family
            .variants
            .iter()
            .enumerate()
            .filter_map(|(pos, &idx)| {
                let option = app.included(idx)?;
                let selected = pos == family.chosen;
                let active = app.is_included_worn(option);
                let fill = parse_swatch(&option.swatch);
                let ring_line = crate::look::mix(look.line, look.quiet, 0.35);
                let circle =
                    container(space().width(16).height(16)).style(move |_| container::Style {
                        background: Some(fill.into()),
                        border: iced::border::rounded(8).width(1).color(ring_line),
                        ..container::Style::default()
                    });
                let dot = button(circle)
                    .padding(3)
                    .style(look.ring(selected))
                    .on_press(Message::GalleryVariant(family_idx, pos));
                let label = if active {
                    format!("{} · {}", option.variant, l.t("en uso", "in use"))
                } else if option.variant.is_empty() {
                    option.family.clone()
                } else {
                    option.variant.clone()
                };
                Some(hint(app, dot, label, tooltip::Position::Top))
            });
        container(Row::with_children(circles).spacing(2).align_y(Center))
            .height(32)
            .center_y(32)
            .into()
    });

    let primary = use_button(
        app,
        if worn {
            UseState::InUse
        } else if putting {
            UseState::Applying
        } else if app.can_wear_now() {
            UseState::Ready
        } else {
            UseState::Disabled
        },
        family_idx,
    );
    let preview = hint(
        app,
        button(container(sign('\u{E7B3}', 15)).center(Fill))
            .width(32)
            .height(32)
            .padding(0)
            .style(look.plain())
            .on_press(Message::GalleryPreview(family_idx)),
        l.t(
            "Ver los 17 cursores y probarlos",
            "See all 17 pointers and try them",
        ),
        tooltip::Position::Top,
    );
    let actions = row![]
        .push(swatches)
        .push(space::horizontal())
        .push(row![preview, primary].spacing(8).align_y(Center))
        .spacing(8)
        .height(32)
        .align_y(Center);

    let body = column![stage, name_row, actions].spacing(10).width(Fill);
    let style = if worn {
        container(body)
            .padding(12)
            .width(Fill)
            .style(look.chosen_card())
    } else {
        container(body).padding(12).width(Fill).style(look.card())
    };
    Some(style.into())
}

fn parse_swatch(hex: &str) -> Color {
    let [red, green, blue] = cursor_core::collection::swatch_rgb(hex).unwrap_or([0x88; 3]);
    Color::from_rgb8(red, green, blue)
}
