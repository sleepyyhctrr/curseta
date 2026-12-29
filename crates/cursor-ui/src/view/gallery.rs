//! The gallery of included cursor packs, ready to apply in one click.

use cursor_core::Role;
use iced::widget::{Row, column, container, image, row, space, text, tooltip};
use iced::{Center, Color, ContentFit, Fill};

use super::animation::try_on;
use super::focus::button;
use super::{
    Piece, action, empty, heading, help, hint, search, sheet, short, sign, style_segments, title,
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
    let restore = app.first_applied().map(|change| {
        action(
            app,
            '\u{E7A7}',
            l.t("Volver a mis cursores", "Restore my cursors"),
        )
        .on_press(Message::GoBefore(change.id))
    });
    let mut head = column![
        heading(
            app,
            l.t("Cursores", "Cursors"),
            Some(found.len()),
            Some(find),
        ),
        row![styles, space::horizontal()]
            .push(restore)
            .spacing(12)
            .align_y(Center),
    ];
    if app.first_applied().is_none() {
        head = head.push(help(
            app,
            if !app.real {
                l.t(
                    "Ensayo: en este sistema todavía no se cambian los cursores.",
                    "Rehearsal: on this system the pointers are not changed yet.",
                )
            } else {
                l.t(
                    "Elige uno con un clic. Podrás volver a tus cursores cuando quieras.",
                    "Pick one in one click. You can return to yours anytime.",
                )
            },
        ));
    }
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
        let has_swatches = chunk
            .iter()
            .any(|&i| app.families.get(i).is_some_and(|f| f.variants.len() > 1));
        let gaps = (chunk.len()..columns).map(|_| space::horizontal().into());
        row(chunk
            .iter()
            .filter_map(|&i| card(app, i, has_swatches))
            .chain(gaps))
        .spacing(GAP)
        .into()
    });
    sheet(app, head, column(rows).spacing(GAP))
}

/// State of the primary "Usar" button on a gallery card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UseState {
    Ready,
    #[allow(dead_code)]
    Applying,
    #[allow(dead_code)]
    Disabled,
    InUse,
}

pub(crate) fn use_button(app: &App, state: UseState, family_idx: usize) -> Piece<'_> {
    let (l, look) = (app.lang, app.look);
    match state {
        UseState::InUse => container(
            row![sign('\u{E73E}', 13), title(l.t("En uso", "In use"), 13)]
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
        UseState::Ready => button(container(title(l.t("Usar", "Use"), 13)).center(Fill))
            .width(84)
            .height(32)
            .padding(0)
            .style(look.soft())
            .on_press(Message::GalleryWear(family_idx))
            .into(),
        UseState::Applying => {
            button(container(title(l.t("Poniendo…", "Applying…"), 12)).center(Fill))
                .width(84)
                .height(32)
                .padding(0)
                .style(look.soft())
                .into()
        }
        UseState::Disabled => button(container(title(l.t("Usar", "Use"), 13)).center(Fill))
            .width(84)
            .height(32)
            .padding(0)
            .style(look.soft())
            .into(),
    }
}

fn card(app: &App, family_idx: usize, _reserve_swatches: bool) -> Option<Piece<'_>> {
    let (l, look) = (app.lang, app.look);
    let family = app.families.get(family_idx)?;
    let inc = app.included(*family.variants.get(family.chosen)?)?;
    let worn = app.is_included_worn(inc);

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
        .then(|| text(short(&inc.variant, 18)).size(12).color(look.quiet));
    let name_row = row![title(short(&family.name, 26), 14), space::horizontal()]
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
                Some(hint(app, dot, label, tooltip::Position::Top).into())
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
        } else {
            UseState::Ready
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
    let hex = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
    if hex.len() == 6
        && let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&hex[0..2], 16),
            u8::from_str_radix(&hex[2..4], 16),
            u8::from_str_radix(&hex[4..6], 16),
        )
    {
        Color::from_rgb8(r, g, b)
    } else {
        Color::from_rgb8(0x88, 0x88, 0x88)
    }
}
