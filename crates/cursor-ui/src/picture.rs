//! Pointers as they are shown: each frame already mixed with what is behind it, so that moving them costs nothing.

use cursor_core::{Image, Pointer};
use iced::widget::image::Handle;

pub const SIDE: u32 = 120;
const CORNER: f32 = 9.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backdrop {
    Dark,
    Light,
    Checker,
}

impl Backdrop {
    fn at(self, x: u32, y: u32) -> [u8; 3] {
        match self {
            Self::Dark => [32, 32, 36],
            Self::Light => [250, 250, 252],
            Self::Checker if (x / 10 + y / 10) % 2 == 0 => [250, 250, 252],
            Self::Checker => [198, 198, 206],
        }
    }
}

/// A pointer ready to be shown. The clock says which of its frames is seen.
pub struct Picture {
    pointer: Pointer,
    frames: Vec<Handle>,
    loose: Vec<(Handle, (f32, f32))>,
}

impl Picture {
    pub fn new(pointer: Pointer, side: u32, backdrop: Backdrop, hotspot: bool) -> Self {
        let mut picture = Self {
            pointer,
            frames: Vec::new(),
            loose: Vec::new(),
        };
        picture.paint(side, backdrop, hotspot);
        picture
    }

    pub fn paint(&mut self, side: u32, backdrop: Backdrop, hotspot: bool) {
        self.loose = self
            .pointer
            .frames()
            .iter()
            .filter_map(|f| f.best(side))
            .map(|i| {
                let aim = (
                    i.hotspot().0 as f32 / i.width() as f32,
                    i.hotspot().1 as f32 / i.height() as f32,
                );
                (
                    Handle::from_rgba(i.width(), i.height(), i.pixels().to_vec()),
                    aim,
                )
            })
            .collect();
        self.frames = self
            .pointer
            .frames()
            .iter()
            .filter_map(|f| f.best(side))
            .map(|i| Handle::from_rgba(SIDE, SIDE, blend(i, side, backdrop, hotspot)))
            .collect();
    }

    /// The shortest time that one of its frames is seen, in milliseconds. Nothing if it does not move.
    pub fn beat(&self) -> Option<u64> {
        self.pointer
            .steps()
            .iter()
            .map(|s| u64::from(s.jiffies) * 1000 / 60)
            .min()
            .filter(|_| self.pointer.is_animated())
    }

    pub fn at(&self, milliseconds: u64) -> Option<Handle> {
        self.frames.get(self.index(milliseconds)?).cloned()
    }

    /// The pointer alone, to move it about, with the place where it clicks as a part of its side.
    pub fn loose(&self, milliseconds: u64) -> Option<(Handle, (f32, f32))> {
        self.loose.get(self.index(milliseconds)?).cloned()
    }

    fn index(&self, milliseconds: u64) -> Option<usize> {
        let now = self.pointer.at(milliseconds)?;
        self.pointer
            .frames()
            .iter()
            .position(|f| std::ptr::eq(f, now))
    }
}

/// The first moment of a pointer, alone and not larger than needed.
pub fn still(pointer: &Pointer, side: u32) -> Option<Handle> {
    let image = pointer.frames().first()?.best(side)?;
    Some(Handle::from_rgba(
        image.width(),
        image.height(),
        image.pixels().to_vec(),
    ))
}

fn blend(image: &Image, side: u32, backdrop: Backdrop, hotspot: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    let left = (SIDE as f32 - side as f32) / 2.0;
    // Pixels of the image for each one of the screen.
    let scale = image.width() as f32 / side as f32;
    let aim = (
        left + (image.hotspot().0 as f32 + 0.5) / scale,
        left + (image.hotspot().1 as f32 + 0.5) / scale,
    );
    for y in 0..SIDE {
        for x in 0..SIDE {
            let [r, g, b, a] = sample(
                image,
                (x as f32 - left) * scale,
                (y as f32 - left) * scale,
                scale,
            );
            let mut colour = backdrop.at(x, y).map(f32::from);
            for (c, over) in colour.iter_mut().zip([r, g, b]) {
                *c = *c * (1.0 - a) + over;
            }
            if hotspot {
                // A ring around the point that clicks, and the point itself.
                let far = (x as f32 + 0.5 - aim.0).hypot(y as f32 + 0.5 - aim.1);
                let cover = (1.2 - (far - 7.0).abs())
                    .clamp(0.0, 1.0)
                    .max((2.2 - far).clamp(0.0, 1.0));
                for (c, amber) in colour.iter_mut().zip([255.0, 179.0, 71.0]) {
                    *c += (amber - *c) * cover;
                }
            }
            out.extend(colour.map(|c| c.round().clamp(0.0, 255.0) as u8));
            // The renderer leaves the corners of a picture square, so they are rounded here.
            let edge = |v: u32| (CORNER - (v.min(SIDE - 1 - v) as f32 + 0.5)).max(0.0);
            out.push(((CORNER + 0.5 - edge(x).hypot(edge(y))).clamp(0.0, 1.0) * 255.0) as u8);
        }
    }
    out
}

/// The average of the pixels that fall on one of the screen, with the colours already weighed by their transparency.
fn sample(image: &Image, x: f32, y: f32, scale: f32) -> [f32; 4] {
    let mut sum = [0.0; 4];
    let steps = (scale.ceil() as u32).max(1);
    for sy in 0..steps {
        for sx in 0..steps {
            let part = |n: u32| (n as f32 + 0.5) / steps as f32 * scale;
            let (px, py) = (x + part(sx), y + part(sy));
            if px < 0.0 || py < 0.0 || px >= image.width() as f32 || py >= image.height() as f32 {
                continue;
            }
            let at = ((py as u32 * image.width() + px as u32) * 4) as usize;
            if let Some(&[r, g, b, a]) = image.pixels().get(at..at + 4) {
                let alpha = f32::from(a) / 255.0;
                for (s, v) in sum.iter_mut().zip([
                    f32::from(r) * alpha,
                    f32::from(g) * alpha,
                    f32::from(b) * alpha,
                    alpha,
                ]) {
                    *s += v;
                }
            }
        }
    }
    sum.map(|v| v / (steps * steps) as f32)
}
