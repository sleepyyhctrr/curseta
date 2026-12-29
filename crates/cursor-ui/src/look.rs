//! The look of the Nirela family. Cromaleta has the same surfaces, shapes and rules in `Appearance.cs` and `App.xaml`,
//! and `brand/SUITE.md` tells them. Each application only has its own accent, which the user can change.

use iced::widget::{button, container, rule, scrollable, slider, text_input, toggler};
use iced::{Background, Border, Color, Shadow, Theme, border, color, theme};
use serde::{Deserialize, Serialize};

/// The themes of the family, with the names that they have in Cromaleta.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Surface {
    #[default]
    Carbon,
    Alabaster,
    Sand,
    Indigo,
    Forest,
    /// Light or dark, as the desktop is.
    System,
}

impl Surface {
    pub const ALL: [Self; 6] = [
        Self::System,
        Self::Carbon,
        Self::Alabaster,
        Self::Sand,
        Self::Indigo,
        Self::Forest,
    ];

    /// The theme that is really seen.
    pub fn seen(self, daylight: bool) -> Self {
        match self {
            Self::System if daylight => Self::Alabaster,
            Self::System => Self::Carbon,
            other => other,
        }
    }
}

/// The seven accents of Cromaleta, and before them the one of Punterola.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Accent {
    #[default]
    Cyan,
    Monochrome,
    Blue,
    Emerald,
    Amber,
    Coral,
    Violet,
    Red,
}

impl Accent {
    pub const ALL: [Self; 8] = [
        Self::Cyan,
        Self::Monochrome,
        Self::Blue,
        Self::Emerald,
        Self::Amber,
        Self::Coral,
        Self::Violet,
        Self::Red,
    ];

    /// Bright on the dark themes and deep on the light ones, so that it can be read on both.
    pub fn colour(self, dark: bool) -> Color {
        let (on_dark, on_light) = match self {
            Self::Cyan => (color!(0x2AD9C5), color!(0x006E65)),
            Self::Monochrome => (color!(0xF4F4F6), color!(0x202024)),
            Self::Blue => (color!(0x62B1FF), color!(0x0057BA)),
            Self::Emerald => (color!(0x48DBA3), color!(0x00684A)),
            Self::Amber => (color!(0xFFBB44), color!(0x8B4900)),
            Self::Coral => (color!(0xFF7889), color!(0xB01943)),
            Self::Violet => (color!(0xB7A0FF), color!(0x6334BC)),
            Self::Red => (color!(0xFF6961), color!(0xB9211B)),
        };
        if dark { on_dark } else { on_light }
    }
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
    /// Behind the pointers of a pack. They may be black or white, so it is in between.
    pub stage: Color,
    dark: bool,
}

impl Look {
    pub fn of(surface: Surface, accent: Accent, daylight: bool) -> Self {
        let surface = surface.seen(daylight);
        // The order of SurfaceFor: canvas, panel, rail, card, field, line, text, muted, quiet.
        let [canvas, panel, rail, card, field, line, text, muted, quiet] = match surface {
            Surface::Carbon | Surface::System => [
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
        let dark = !matches!(surface, Surface::Alabaster | Surface::Sand);
        let (ink, danger) = if dark {
            (color!(0x101012), color!(0xFF9A9E))
        } else {
            (Color::WHITE, color!(0xB82944))
        };
        let stage = match surface {
            Surface::Carbon | Surface::System => color!(0x6C6F79),
            Surface::Alabaster => color!(0x898C97),
            Surface::Sand => color!(0x968C7D),
            Surface::Indigo => color!(0x656D91),
            Surface::Forest => color!(0x607869),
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
            accent: accent.colour(dark),
            ink,
            danger,
            stage,
            dark,
        }
    }

    pub fn theme(self, fresh: bool) -> Theme {
        let mut background = self.rail;
        if fresh {
            background.b += 1e-4;
        }
        Theme::custom(
            "Nirela",
            theme::Palette {
                background,
                text: self.text,
                primary: self.accent,
                success: self.accent,
                warning: color!(0xFFB347),
                danger: self.danger,
            },
        )
    }

    pub fn dark(self) -> bool {
        self.dark
    }

    /// What is chosen, with a breath of the accent: `ActivePill` in Cromaleta. The monochrome one leaves it neutral.
    fn chosen(self) -> Color {
        mix(self.field, self.accent, if self.dark { 0.13 } else { 0.08 })
    }
    fn tint(self) -> Color {
        mix(
            self.canvas,
            self.accent,
            if self.dark { 0.13 } else { 0.09 },
        )
    }

    /// The rounded panels that float on the rail.
    pub fn island(self, back: Color) -> impl Fn(&Theme) -> container::Style {
        move |_| boxed(back, round(Some(self.line), 14.0))
    }
    pub fn card(self) -> impl Fn(&Theme) -> container::Style {
        move |_| boxed(self.card, round(Some(self.line), 10.0))
    }
    pub fn chosen_card(self) -> impl Fn(&Theme) -> container::Style {
        move |_| boxed(self.tint(), round(Some(self.accent), 10.0))
    }
    pub fn notice(self, bad: bool) -> impl Fn(&Theme) -> container::Style {
        move |_| {
            boxed(
                self.field,
                round(Some(if bad { self.danger } else { self.line }), 10.0),
            )
        }
    }
    /// Where a file is about to fall.
    pub fn landing(self) -> impl Fn(&Theme) -> container::Style {
        move |_| {
            let mut style = boxed(self.tint(), round(Some(self.accent), 20.0));
            style.border.width = 2.0;
            style
        }
    }
    /// What is under the landing, further away.
    pub fn veil(self) -> impl Fn(&Theme) -> container::Style {
        move |_| boxed(self.rail.scale_alpha(0.8), round(None, 0.0))
    }
    pub fn stage(self, radius: f32) -> impl Fn(&Theme) -> container::Style {
        move |_| boxed(self.stage, round(None, radius))
    }
    pub fn block(self, back: Color, radius: f32) -> impl Fn(&Theme) -> container::Style {
        move |_| boxed(back, round(None, radius))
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
    /// A quieter main button for repeated cards, lighting up when pointed at.
    pub fn soft(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        move |_, status| match status {
            button::Status::Active => face(Some(self.chosen()), self.accent, round(None, 9.0)),
            button::Status::Hovered => face(Some(self.accent), self.ink, round(None, 9.0)),
            button::Status::Pressed => face(
                Some(mix(self.accent, self.ink, 0.15)),
                self.ink,
                round(None, 9.0),
            ),
            button::Status::Disabled => {
                face(Some(self.field), self.quiet, round(Some(self.line), 9.0))
            }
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
            (true, _) => face(Some(self.chosen()), self.accent, round(None, 8.0)),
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
            (true, _) => face(Some(self.tint()), self.text, round(Some(self.accent), 10.0)),
            (false, true) => face(Some(self.card), self.text, round(Some(self.line), 10.0)),
            (false, false) => face(None, self.text, round(Some(Color::TRANSPARENT), 10.0)),
        }
    }
    /// A line of a list that is a button all of it.
    pub fn row(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        move |_, status| {
            let back = if over(status) {
                mix(self.card, self.text, 0.07)
            } else {
                self.card
            };
            face(Some(back), self.text, round(None, 10.0))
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
    /// A colour to choose: the ring says which one it is.
    pub fn ring(self, on: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
        move |_, status| {
            let line = match (on, over(status)) {
                (true, _) => self.text,
                (false, true) => self.quiet,
                (false, false) => Color::TRANSPARENT,
            };
            let mut style = face(None, self.text, round(Some(line), 99.0));
            style.border.width = 2.0;
            style
        }
    }
    /// Thin, and without a groove.
    pub fn scroll(self) -> impl Fn(&Theme, scrollable::Status) -> scrollable::Style {
        move |theme, status| {
            let mut style = scrollable::default(theme, status);
            let held = match status {
                scrollable::Status::Active { .. } => false,
                scrollable::Status::Hovered {
                    is_vertical_scrollbar_hovered: held,
                    ..
                }
                | scrollable::Status::Dragged {
                    is_vertical_scrollbar_dragged: held,
                    ..
                } => held,
            };
            style.vertical_rail.background = None;
            style.vertical_rail.scroller.background =
                mix(self.line, self.text, if held { 0.45 } else { 0.18 }).into();
            style.vertical_rail.scroller.border = round(None, 3.0);
            style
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
            style.background = if on { self.accent } else { self.line }.into();
            style.foreground = if on { self.ink } else { self.muted }.into();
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
pub fn mix(a: Color, b: Color, much: f32) -> Color {
    Color::from_rgb(
        a.r + (b.r - a.r) * much,
        a.g + (b.g - a.g) * much,
        a.b + (b.b - a.b) * much,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light(c: Color) -> f32 {
        let [r, g, b, _] = c.into_linear();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }
    fn contrast(a: Color, b: Color) -> f32 {
        let (a, b) = (light(a), light(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn every_accent_can_be_read_in_every_theme() {
        for surface in Surface::ALL {
            for daylight in [false, true] {
                for accent in Accent::ALL {
                    let look = Look::of(surface, accent, daylight);
                    for (what, ink, back) in [
                        ("the main action", look.ink, look.accent),
                        ("a link", look.accent, look.canvas),
                        ("a link of the inspector", look.accent, look.panel),
                        ("what is chosen", look.accent, look.chosen()),
                        ("a chosen piece", look.quiet, look.tint()),
                        ("text on a chosen card", look.text, look.tint()),
                        ("accent on a chosen card", look.accent, look.tint()),
                    ] {
                        let much = contrast(ink, back);
                        assert!(much >= 4.5, "{what}: {surface:?} {accent:?} {much:.2}");
                    }
                }
            }
        }
    }

    #[test]
    fn black_and_white_pointers_are_seen_on_the_stage() {
        for surface in Surface::ALL {
            let stage = Look::of(surface, Accent::Cyan, false).stage;
            assert!(contrast(stage, Color::WHITE) >= 3.0, "{surface:?}");
            assert!(contrast(stage, Color::BLACK) >= 3.0, "{surface:?}");
        }
    }
}
