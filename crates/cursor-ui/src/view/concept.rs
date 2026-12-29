//! Pointers from a few numbers. It is a toy, so it lives behind Settings.

use cursor_core::Role;
use iced::keyboard::key::Named;
use iced::widget::{Row, column, container, row, slider, space};
use iced::{Center, Color, Fill};

use super::animation::{Fit, preview};
use super::{Piece, action, dot, pack, segments, sheet, title, txt};
use crate::{App, Message, Page, look::Look};

const COLOURS: [(&str, &str); 6] = [
    ("#8AF5E6", "#12A594"),
    ("#FFD9A0", "#F08C1E"),
    ("#C3E4FF", "#3E9BE8"),
    ("#FFB9B9", "#E8505B"),
    ("#DCCBFF", "#7E57E0"),
    ("#FFFFFF", "#C9CDD6"),
];

pub fn page(app: &App) -> Piece<'_> {
    let (l, look) = (app.lang, app.look);
    let role = app.concept.role;
    let picture = match &app.concept_shown {
        Some(picture) => preview(
            picture,
            role,
            app.animating() == Some(role),
            224.0,
            Fit::Tile,
        ),
        None => space().width(224).height(224).into(),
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
    let colours = COLOURS.map(|(top, bottom)| {
        dot(
            app,
            bottom.parse().unwrap_or(Color::BLACK),
            app.concept.fill[0] == top,
            Message::ConceptColour(top, bottom),
        )
        .into()
    });
    let name = |words: &'static str| txt(app, words).size(12).color(look.quiet).width(56);
    let controls = column![
        roles,
        Row::with_children(colours).spacing(6),
        row![
            name(l.t("Borde", "Border")),
            number(
                look,
                app.concept.border_width,
                4.0,
                0.1,
                Message::ConceptBorder
            )
        ]
        .align_y(Center),
        row![
            name(l.t("Sombra", "Shadow")),
            number(look, app.concept.shadow, 1.0, 0.05, Message::ConceptShadow)
        ]
        .align_y(Center),
        action(
            app,
            '\u{E74E}',
            l.t("Guardar como cursor", "Save as a pointer")
        )
        .on_press(Message::ConceptSave),
        action(
            app,
            '\u{E710}',
            l.t("Guardar en la biblioteca", "Save to library")
        )
        .on_press(Message::ConceptKeep),
    ]
    .spacing(18);
    let controls = container(controls).width(380);
    let head = row![
        pack::back(app, l.t("Ajustes", "Settings"), Page::Settings),
        title(app, l.t("Conceptos", "Concepts"), 20)
    ]
    .spacing(12)
    .height(38)
    .align_y(Center);
    sheet(
        app,
        column![head, pack::tools(app)],
        row![picture, controls].spacing(28).width(Fill),
    )
}

fn number(look: Look, value: f32, max: f32, step: f32, say: fn(f32) -> Message) -> Piece<'static> {
    super::focus::control(
        slider(0.0..=max, value, say)
            .step(step)
            .style(look.slider()),
        move |key, _| {
            let next = match key {
                Named::ArrowLeft | Named::ArrowDown => value - step,
                Named::ArrowRight | Named::ArrowUp => value + step,
                Named::Home => 0.0,
                Named::End => max,
                _ => return None,
            };
            Some(say(((next / step).round() * step).clamp(0.0, max)))
        },
    )
}
