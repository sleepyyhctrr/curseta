//! Pointers from a few numbers. It is a toy, so it lives behind Settings.

use cursor_core::Role;
use iced::widget::{Row, column, container, image, row, slider, space, text};
use iced::{Center, Color, Fill};

use super::{Piece, action, dot, pack, segments, sheet, title};
use crate::{App, Message, Page};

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
    let picture: Piece = match app
        .concept_shown
        .as_ref()
        .and_then(|p| p.at(app.time(app.concept.role)))
    {
        Some(handle) => image(handle).width(224).height(224).into(),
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
    let name = |words: &'static str| text(words).size(12).color(look.quiet).width(56);
    let controls = column![
        roles,
        Row::with_children(colours).spacing(6),
        row![
            name(l.t("Borde", "Border")),
            slider(0.0..=4.0, app.concept.border_width, Message::ConceptBorder)
                .step(0.1_f32)
                .style(look.slider())
        ]
        .align_y(Center),
        row![
            name(l.t("Sombra", "Shadow")),
            slider(0.0..=1.0, app.concept.shadow, Message::ConceptShadow)
                .step(0.05_f32)
                .style(look.slider())
        ]
        .align_y(Center),
        action(
            app,
            '\u{E74E}',
            l.t("Guardar como cursor", "Save as a pointer")
        )
        .on_press(Message::ConceptSave),
    ]
    .spacing(18);
    let controls = container(controls).width(380);
    let head = row![
        pack::back(app, l.t("Ajustes", "Settings"), Page::Settings),
        title(l.t("Conceptos", "Concepts"), 20)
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
