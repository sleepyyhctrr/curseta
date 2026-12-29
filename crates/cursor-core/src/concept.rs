//! Pointers drawn from numbers. They are concepts to show the idea, not a pack to use: the good ones already exist.

use serde::{Deserialize, Serialize};

use crate::{Error, Frame, Image, Pointer, Result, Role, Step};

/// The numbers of a drawing, on a board of 32x32.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Concept {
    pub role: Role,
    /// `#RRGGBB`, from the top to the bottom.
    pub fill: [String; 2],
    pub border: String,
    pub border_width: f32,
    /// From 0 to 1.
    pub shadow: f32,
    pub hotspot: (f32, f32),
}

impl Concept {
    pub fn sample(role: Role) -> Self {
        let hotspot = match role {
            Role::Arrow => (5.0, 3.0),
            Role::Hand => (11.0, 3.0),
            _ => (16.0, 16.0),
        };
        Self {
            role,
            fill: ["#8AF5E6".into(), "#12A594".into()],
            border: "#071013".into(),
            border_width: 1.5,
            shadow: 0.35,
            hotspot,
        }
    }

    pub fn draw(&self, sides: &[u32]) -> Result<Pointer> {
        let numbers = [
            self.border_width,
            self.shadow,
            self.hotspot.0,
            self.hotspot.1,
        ];
        if numbers.iter().any(|n| !n.is_finite())
            || !(0.0..=4.0).contains(&self.border_width)
            || !(0.0..=1.0).contains(&self.shadow)
        {
            return Err(Error::Preset("a number out of its range"));
        }
        let (Some(first), Some(last), Some(border)) = (
            colour(&self.fill[0]),
            colour(&self.fill[1]),
            colour(&self.border),
        ) else {
            return Err(Error::Preset("colours are written as #RRGGBB"));
        };
        let count: u32 = if self.role == Role::Wait { 24 } else { 1 };
        let mut frames = Vec::new();
        for n in 0..count {
            let turn = n as f32 / count as f32;
            let images = sides
                .iter()
                .map(|side| self.image(*side, turn, first, last, border))
                .collect::<Result<_>>()?;
            frames.push(Frame::new(images)?);
        }
        let steps = (0..frames.len())
            .map(|frame| Step { frame, jiffies: 3 })
            .collect();
        Pointer::animated(frames, steps)
    }

    fn image(
        &self,
        side: u32,
        turn: f32,
        first: [f32; 3],
        last: [f32; 3],
        border: [f32; 3],
    ) -> Result<Image> {
        if !(16..=256).contains(&side) {
            return Err(Error::Preset("sizes go from 16 to 256"));
        }
        let scale = side as f32 / 32.0;
        let hot = |v: f32| v * scale;
        if self.hotspot.0 < 0.0
            || self.hotspot.1 < 0.0
            || self.hotspot.0 >= 32.0
            || self.hotspot.1 >= 32.0
        {
            return Err(Error::Hotspot {
                x: hot(self.hotspot.0) as u32,
                y: hot(self.hotspot.1) as u32,
                width: side,
                height: side,
            });
        }
        // At small sizes a thin border would be lost between two pixels.
        let border_width = if self.border_width > 0.0 {
            self.border_width.max(1.0 / scale)
        } else {
            0.0
        };
        let mut pixels = Vec::with_capacity((side * side * 4) as usize);
        for y in 0..side {
            for x in 0..side {
                let (px, py) = ((x as f32 + 0.5) / scale, (y as f32 + 0.5) / scale);
                let distance = shape(self.role, px, py, turn);
                let cover = |d: f32| (0.5 - d * scale).clamp(0.0, 1.0);
                let (inside, whole) = (cover(distance), cover(distance - border_width));
                let below = shape(self.role, px - 0.6, py - 1.2, turn) - border_width;
                let shade =
                    self.shadow * (1.0 - (below + 0.5) / 2.0).clamp(0.0, 1.0) * (1.0 - whole);
                let alpha = whole + shade;
                let down = (py / 32.0).clamp(0.0, 1.0);
                for c in 0..3 {
                    let fill = first[c] + (last[c] - first[c]) * down;
                    let mixed = border[c]
                        + (fill - border[c]) * if whole > 0.0 { inside / whole } else { 0.0 };
                    pixels.push(if alpha > 0.0 {
                        (mixed * whole / alpha * 255.0).round() as u8
                    } else {
                        0
                    });
                }
                pixels.push((alpha.min(1.0) * 255.0).round() as u8);
            }
        }
        Image::new(
            side,
            side,
            (hot(self.hotspot.0) as u32, hot(self.hotspot.1) as u32),
            pixels,
        )
    }
}

fn colour(text: &str) -> Option<[f32; 3]> {
    let hex = text
        .strip_prefix('#')
        .filter(|h| h.len() == 6 && h.is_ascii())?;
    let part = |i: usize| {
        u8::from_str_radix(&hex[i..i + 2], 16)
            .ok()
            .map(|v| f32::from(v) / 255.0)
    };
    Some([part(0)?, part(2)?, part(4)?])
}

/// How far a point is from the edge of the drawing. Inside it is negative.
fn shape(role: Role, x: f32, y: f32, turn: f32) -> f32 {
    let bar = |cx: f32, cy: f32, w: f32, h: f32, r: f32| {
        let (dx, dy) = ((x - cx).abs() - w + r, (y - cy).abs() - h + r);
        dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r
    };
    match role {
        Role::Hand => [
            // The index finger is the first one, with the other three beside it and the thumb below.
            bar(11.0, 11.5, 2.1, 9.0, 2.1),
            bar(15.1, 16.0, 1.9, 4.6, 1.9),
            bar(18.7, 16.6, 1.8, 4.2, 1.8),
            bar(22.1, 17.6, 1.7, 3.8, 1.7),
            bar(16.35, 21.8, 7.45, 6.2, 3.4),
            bar(7.4, 19.6, 1.7, 3.2, 1.7),
            bar(9.0, 21.6, 2.4, 2.0, 1.6),
        ]
        .into_iter()
        .fold(f32::MAX, f32::min),
        Role::IBeam => bar(16.0, 16.0, 1.1, 10.0, 0.5)
            .min(bar(16.0, 6.0, 4.0, 1.1, 0.5))
            .min(bar(16.0, 26.0, 4.0, 1.1, 0.5)),
        Role::Wait => {
            // Three quarters of a ring that goes round.
            let angle = turn * std::f32::consts::TAU;
            let (dx, dy) = (x - 16.0, y - 16.0);
            let (rx, ry) = (
                dx * angle.cos() + dy * angle.sin(),
                dy * angle.cos() - dx * angle.sin(),
            );
            let ring = (dx.hypot(dy) - 9.0).abs() - 2.2;
            ring.max(rx.min(ry))
        }
        Role::SizeAll => {
            let tip = |a: [(f32, f32); 3]| polygon(&a, x, y);
            [
                bar(16.0, 16.0, 9.0, 1.2, 0.3),
                bar(16.0, 16.0, 1.2, 9.0, 0.3),
                tip([(16.0, 3.0), (20.5, 8.5), (11.5, 8.5)]),
                tip([(16.0, 29.0), (11.5, 23.5), (20.5, 23.5)]),
                tip([(3.0, 16.0), (8.5, 11.5), (8.5, 20.5)]),
                tip([(29.0, 16.0), (23.5, 20.5), (23.5, 11.5)]),
            ]
            .into_iter()
            .fold(f32::MAX, f32::min)
        }
        _ => polygon(
            &[
                (5.0, 3.0),
                (5.0, 25.0),
                (10.6, 19.8),
                (14.2, 28.0),
                (18.2, 26.3),
                (14.7, 18.3),
                (22.6, 17.6),
            ],
            x,
            y,
        ),
    }
}

fn polygon(points: &[(f32, f32)], x: f32, y: f32) -> f32 {
    let (mut nearest, mut inside) = (f32::MAX, false);
    let before = points.iter().cycle().skip(points.len().saturating_sub(1));
    for (&(ax, ay), &(bx, by)) in points.iter().zip(before) {
        let (ex, ey, wx, wy) = (bx - ax, by - ay, x - ax, y - ay);
        let t = ((wx * ex + wy * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
        nearest = nearest.min((wx - ex * t).hypot(wy - ey * t));
        if (ay > y) != (by > y) && x < (bx - ax) * (y - ay) / (by - ay) + ax {
            inside = !inside;
        }
    }
    if inside { -nearest } else { nearest }
}
