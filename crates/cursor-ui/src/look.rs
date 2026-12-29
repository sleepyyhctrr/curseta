//! The look of the Nirela family. Cromaleta has the same surfaces, shapes and rules in `Appearance.cs` and `App.xaml`,
//! and `brand/SUITE.md` tells them. Each application only has its own accent, and only the main action wears it.

use iced::widget::{button, container, rule, slider, text_input, toggler};
use iced::{Background, Border, Color, Shadow, Theme, border, color, theme};
use serde::{Deserialize, Serialize};

/// The five themes of the family, with the names that they have in Cromaleta.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Surface {
    #[default]
    Carbon,
    Alabaster,
    Sand,
    Indigo,
    Forest,
}

impl Surface {
    pub const ALL: [Self; 5] = [
        Self::Carbon,
        Self::Alabaster,
        Self::Sand,
        Self::Indigo,
        Self::Forest,
    ];
}

#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub canvas: Color,
    pub panel: Color,
    pub rail: Color,
    pub card: Color,
    pub field: Color,
    pub line: Color,
    pub text: Color,
    pub muted: Color,
    pub quiet: Color,
    pub accent: Color,
    pub ink: Color,
    pub danger: Color,
}

impl Look {
    pub fn of(surface: Surface) -> Self {
        // The order of SurfaceFor: canvas, panel, rail, card, field, line, text, muted, quiet.
        let [canvas, panel, rail, card, field, line, text, muted, quiet] = match surface {
            Surface::Carbon => [
                color!(0x09090B),
                color!(0x101012),
                color!(0x000000),
                color!(0x18181B),
                color!(0x1C1C1F),
                color!(0x29292D),
                color!(0xF6F6F8),
                color!(0xB4B4BD),
                color!(0x9999A3),
            ],
            Surface::Alabaster => [
                color!(0xFFFFFF),
                color!(0xFAFAFC),
                color!(0xEFEFF2),
                color!(0xF5F5F7),
                color!(0xEFEFF2),
                color!(0xDEDEE3),
                color!(0x19191D),
                color!(0x56565F),
                color!(0x656570),
            ],
            Surface::Sand => [
                color!(0xFCFAF6),
                color!(0xF8F5EE),
                color!(0xF1ECE2),
                color!(0xF2EEE6),
                color!(0xEEE8DD),
                color!(0xDDD5C8),
                color!(0x241F18),
                color!(0x60584C),
                color!(0x6E6254),
            ],
            Surface::Indigo => [
                color!(0x0B0D18),
                color!(0x101322),
                color!(0x05070E),
                color!(0x161A2E),
                color!(0x1B2037),
                color!(0x282E4A),
                color!(0xF2F4FF),
                color!(0xB2BAD6),
                color!(0x939DBD),
            ],
            Surface::Forest => [
                color!(0x0B120E),
                color!(0x0F1913),
                color!(0x050A07),
                color!(0x15231A),
                color!(0x19291F),
                color!(0x253A2D),
                color!(0xEFF8F2),
                color!(0xA9C3B3),
                color!(0x90AC9D),
            ],
        };
        let light = matches!(surface, Surface::Alabaster | Surface::Sand);
        let (accent, ink, danger) = if light {
            (color!(0x006E65), Color::WHITE, color!(0xB3261E))
        } else {
            (color!(0x2AD9C5), color!(0x04201C), color!(0xFF9A9E))
        };
        Self {
            canvas,
            panel,
            rail,
            card,
            field,
            line,
            text,
            muted,
            quiet,
            accent,
            ink,
            danger,
        }
    }

    pub fn theme(self) -> Theme {
        Theme::custom(
            "Nirela",
            theme::Palette {
                background: self.rail,
                text: self.text,
                primary: self.accent,
                success: self.accent,
                warning: color!(0xFFB347),
                danger: self.danger,
            },
        )
    }

    /// What is chosen, always neutral: the colour is of the pictures and of the main action.
    fn chosen(self) -> Color {
        mix(self.field, self.text, 0.14)
    }

    /// The rounded panels that float on the rail.
    pub fn island(self, back: Color) -> impl Fn(&Theme) -> container::Style {
        move |_| boxed(back, round(Some(self.line), 14.0))
    }
    pub fn card(self) -> impl Fn(&Theme) -> container::Style {
        move |_| boxed(self.card, round(Some(self.line), 10.0))
    }
    pub fn notice(self, bad: bool) -> impl Fn(&Theme) -> container::Style {
        move |_| {
            boxed(
                self.field,
                round(Some(if bad { self.danger } else { self.line }), 10.0),
            )
        }
    }
    /// The groove of a segmented control.
    pub fn groove(self) -> impl Fn(&Theme) -> container::Style {
        move |_| boxed(self.field, round(None, 9.0))
    }

    pub fn main(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        move |_, status| match status {
            button::Status::Disabled => {
                face(Some(self.field), self.quiet, round(Some(self.line), 9.0))
            }
            button::Status::Hovered => face(
                Some(mix(self.accent, self.text, 0.15)),
                self.ink,
                round(None, 9.0),
            ),
            button::Status::Pressed => face(
                Some(mix(self.accent, self.ink, 0.15)),
                self.ink,
                round(None, 9.0),
            ),
            button::Status::Active => face(Some(self.accent), self.ink, round(None, 9.0)),
        }
    }
    pub fn plain(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        move |_, status| {
            let back = if over(status) {
                mix(self.field, self.text, 0.07)
            } else {
                self.field
            };
            face(
                Some(back),
                if status == button::Status::Disabled {
                    self.quiet
                } else {
                    self.text
                },
                round(Some(self.line), 9.0),
            )
        }
    }
    /// A page of the side bar, or one of the options of a segmented control.
    pub fn choice(self, on: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
        move |_, status| match (on, over(status)) {
            (true, _) => face(Some(self.chosen()), self.text, round(None, 8.0)),
            (false, true) => face(
                Some(mix(self.rail, self.text, 0.07)),
                self.text,
                round(None, 8.0),
            ),
            (false, false) => face(None, self.muted, round(None, 8.0)),
        }
    }
    /// A piece of the library: nothing around it until it is pointed at or chosen.
    pub fn tile(self, on: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
        move |_, status| match (on, over(status)) {
            (true, _) => face(
                Some(mix(self.canvas, self.text, 0.1)),
                self.text,
                round(Some(self.text), 10.0),
            ),
            (false, true) => face(Some(self.card), self.text, round(Some(self.line), 10.0)),
            (false, false) => face(None, self.text, round(Some(Color::TRANSPARENT), 10.0)),
        }
    }
    pub fn link(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        move |_, status| {
            face(
                None,
                if over(status) { self.text } else { self.accent },
                round(None, 4.0),
            )
        }
    }
    pub fn rule(self) -> impl Fn(&Theme) -> rule::Style {
        move |_| rule::Style {
            color: self.line,
            radius: 0.0.into(),
            fill_mode: rule::FillMode::Full,
            snap: true,
        }
    }
    pub fn input(self) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
        move |_, status| text_input::Style {
            background: self.field.into(),
            border: round(
                Some(if matches!(status, text_input::Status::Focused { .. }) {
                    self.accent
                } else {
                    self.line
                }),
                9.0,
            ),
            icon: self.quiet,
            placeholder: self.quiet,
            value: self.text,
            selection: mix(self.field, self.accent, 0.45),
        }
    }
    pub fn slider(self) -> impl Fn(&Theme, slider::Status) -> slider::Style {
        move |theme, status| {
            let mut style = slider::default(theme, status).with_circular_handle(7);
            style.rail.backgrounds = (self.accent.into(), self.line.into());
            style.rail.width = 4.0;
            style.handle.background = Color::WHITE.into();
            style.handle.border_color = self.line;
            style.handle.border_width = 1.0;
            style
        }
    }
    pub fn toggle(self) -> impl Fn(&Theme, toggler::Status) -> toggler::Style {
        move |theme, status| {
            let on = matches!(
                status,
                toggler::Status::Active { is_toggled: true }
                    | toggler::Status::Hovered { is_toggled: true }
            );
            let mut style = toggler::default(theme, status);
            style.background = if on { self.text } else { self.line }.into();
            style.foreground = if on { self.canvas } else { self.muted }.into();
            style
        }
    }
}

fn boxed(back: Color, border: Border) -> container::Style {
    container::Style {
        background: Some(back.into()),
        border,
        ..container::Style::default()
    }
}
fn round(line: Option<Color>, radius: f32) -> Border {
    border::rounded(radius)
        .width(if line.is_some() { 1 } else { 0 })
        .color(line.unwrap_or(Color::TRANSPARENT))
}
fn face(back: Option<Color>, text: Color, border: Border) -> button::Style {
    button::Style {
        background: back.map(Background::Color),
        text_color: text,
        border,
        shadow: Shadow::default(),
        snap: true,
    }
}
fn over(status: button::Status) -> bool {
    matches!(status, button::Status::Hovered | button::Status::Pressed)
}
fn mix(a: Color, b: Color, much: f32) -> Color {
    Color::from_rgb(
        a.r + (b.r - a.r) * much,
        a.g + (b.g - a.g) * much,
        a.b + (b.b - a.b) * much,
    )
}
