//! Pointers as they are shown: each frame already mixed with what is behind it, so that moving them costs nothing.

use std::cell::OnceCell;

use cursor_core::{Image, Pointer};
use iced::widget::image::Handle;

pub const SIDE: u32 = 112;
/// The one of the inspector.
const LARGE: u32 = 96;
/// Fifteen times in a second are enough to see that something turns.
const SHORTEST: u64 = 66;
const CORNER: f32 = 9.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backdrop {
    Dark,
    Light,
    Checker,
}

impl Backdrop {
    /// A small piece of it, to choose it by how it looks.
    pub fn sample(self) -> Handle {
        const SIDE: u32 = 36;
        let mut out = Vec::with_capacity((SIDE * SIDE * 4) as usize);
        for y in 0..SIDE {
            for x in 0..SIDE {
                let middle = |v: u32| v as f32 + 0.5 - SIDE as f32 / 2.0;
                let far = middle(x).hypot(middle(y));
                // A thin grey edge, so that the light one is seen on the light themes and the dark one on the dark ones.
                let [r, g, b] = if far > SIDE as f32 / 2.0 - 2.5 {
                    [128, 128, 138]
                } else {
                    self.at(x + 2, y + 2)
                };
                let cover = (SIDE as f32 / 2.0 - far).clamp(0.0, 1.0);
                out.extend([r, g, b, (cover * 255.0) as u8]);
            }
        }
        Handle::from_rgba(SIDE, SIDE, out)
    }

    fn at(self, x: u32, y: u32) -> [u8; 3] {
        match self {
            Self::Dark => [32, 32, 36],
            Self::Light => [250, 250, 252],
            Self::Checker if (x / 10 + y / 10) % 2 == 0 => [250, 250, 252],
            Self::Checker => [198, 198, 206],
        }
    }
}

/// A pointer ready to be shown. The clock says which of its frames is seen, and each one is prepared the first time.
#[derive(Debug)]
pub struct Picture {
    pointer: Pointer,
    round: u64,
    side: u32,
    backdrop: Backdrop,
    hotspot: bool,
    frames: Vec<OnceCell<Handle>>,
    loose: Vec<OnceCell<(Handle, (f32, f32))>>,
    snug: Vec<OnceCell<Handle>>,
    square: OnceCell<Option<(i64, i64, i64)>>,
}

impl Picture {
    pub fn new(pointer: Pointer, side: u32, backdrop: Backdrop, hotspot: bool) -> Self {
        let round = pointer
            .steps()
            .iter()
            .map(|step| u64::from(step.jiffies))
            .sum();
        let count = pointer.frames().len();
        Self {
            pointer,
            round,
            side,
            backdrop,
            hotspot,
            frames: vec![OnceCell::new(); count],
            loose: vec![OnceCell::new(); count],
            snug: vec![OnceCell::new(); count],
            square: OnceCell::new(),
        }
    }

    pub fn paint(&mut self, side: u32, backdrop: Backdrop, hotspot: bool) {
        (self.side, self.backdrop, self.hotspot) = (side, backdrop, hotspot);
        self.frames.fill(OnceCell::new());
        self.loose.fill(OnceCell::new());
    }

    /// Makes what is seen when a pack opens. It is for the packs that are read away from the window.
    pub fn prepare(&self) {
        self.at(0);
        self.snug(0);
    }

    pub fn moves(&self) -> bool {
        self.pointer.is_animated()
    }

    /// Find the next change, including repeated frames and the end of the loop.
    pub fn next_change(&self, ms: u64) -> Option<u64> {
        let (index, whole_steps) = self.step(ms);
        let steps = self.pointer.steps();
        let current = steps[index].frame;
        let mut end = whole_steps;
        for offset in 0..steps.len() {
            let step = steps[(index + offset) % steps.len()];
            if step.frame != current {
                return Some((end * 1000).div_ceil(60).max(ms + SHORTEST));
            }
            end += u64::from(step.jiffies);
        }
        None
    }

    pub fn at(&self, milliseconds: u64) -> Option<Handle> {
        let (index, image) = self.image(milliseconds, self.side)?;
        let blended = || {
            let pixels = blend(image, self.side, self.backdrop, self.hotspot);
            Handle::from_rgba(SIDE, SIDE, pixels)
        };
        Some(self.frames.get(index)?.get_or_init(blended).clone())
    }

    /// The pointer alone, to move it about, with the place where it clicks as a part of its side.
    pub fn loose(&self, milliseconds: u64) -> Option<(Handle, (f32, f32))> {
        let (index, i) = self.image(milliseconds, self.side)?;
        let alone = || {
            let aim = (
                i.hotspot().0 as f32 / i.width() as f32,
                i.hotspot().1 as f32 / i.height() as f32,
            );
            let pixels = i.pixels().to_vec();
            (Handle::from_rgba(i.width(), i.height(), pixels), aim)
        };
        Some(self.loose.get(index)?.get_or_init(alone).clone())
    }

    /// The pointer alone, large and in the middle, for the inspector. It does not depend on how the others are looked at.
    pub fn snug(&self, milliseconds: u64) -> Option<Handle> {
        let square = *self.square.get_or_init(|| {
            let frames = self.pointer.frames().iter();
            bounds(&frames.filter_map(|f| f.best(LARGE)).collect::<Vec<_>>())
        });
        let square = square?;
        let (index, image) = self.image(milliseconds, LARGE)?;
        let large = || cut(image, square);
        Some(self.snug.get(index)?.get_or_init(large).clone())
    }

    fn image(&self, milliseconds: u64, side: u32) -> Option<(usize, &Image)> {
        let index = self.index(milliseconds);
        Some((index, self.pointer.frames().get(index)?.best(side)?))
    }

    /// Its sizes and where it clicks in the largest one.
    pub fn sizes(&self) -> Vec<u32> {
        let mut sizes: Vec<u32> = self
            .pointer
            .frames()
            .first()
            .map(|f| f.images().iter().map(Image::width).collect())
            .unwrap_or_default();
        sizes.sort_unstable();
        sizes
    }

    fn index(&self, milliseconds: u64) -> usize {
        self.pointer.steps()[self.step(milliseconds).0].frame
    }

    fn step(&self, milliseconds: u64) -> (usize, u64) {
        let jiffies = milliseconds * 60 / 1000;
        let mut start = jiffies - jiffies.checked_rem(self.round).unwrap_or(jiffies);
        for (index, step) in self.pointer.steps().iter().enumerate() {
            let end = start + u64::from(step.jiffies);
            if jiffies < end {
                return (index, start);
            }
            start = end;
        }
        (0, 0)
    }
}

/// The first moment of a pointer, without the empty space around it.
pub fn still(pointer: &Pointer, side: u32) -> Option<Handle> {
    let image = pointer.frames().first()?.best(side)?;
    Some(cut(image, bounds(&[image])?))
}

/// The square around what is seen in some images of the same size: its corner and its side.
fn bounds(images: &[&Image]) -> Option<(i64, i64, i64)> {
    let (mut left, mut top, mut right, mut bottom) = (i64::MAX, i64::MAX, -1, -1);
    for image in images {
        for (i, pixel) in image.pixels().as_chunks::<4>().0.iter().enumerate() {
            if pixel[3] > 24 {
                let (x, y) = (
                    (i as u32 % image.width()) as i64,
                    (i as u32 / image.width()) as i64,
                );
                (left, top, right, bottom) = (left.min(x), top.min(y), right.max(x), bottom.max(y));
            }
        }
    }
    if right < 0 {
        return None;
    }
    let side = (right - left).max(bottom - top) + 1;
    Some((
        left - (side - 1 - (right - left)) / 2,
        top - (side - 1 - (bottom - top)) / 2,
        side,
    ))
}

fn cut(image: &Image, (left, top, side): (i64, i64, i64)) -> Handle {
    let mut out = Vec::with_capacity((side * side * 4) as usize);
    for y in top..top + side {
        for x in left..left + side {
            let inside = (0..i64::from(image.width())).contains(&x)
                && (0..i64::from(image.height())).contains(&y);
            let at = ((y * i64::from(image.width()) + x) * 4) as usize;
            out.extend_from_slice(if inside {
                image.pixels().get(at..at + 4).unwrap_or(&[0; 4])
            } else {
                &[0; 4]
            });
        }
    }
    Handle::from_rgba(side as u32, side as u32, out)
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

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use cursor_core::{Role, concept::Concept};

    #[test]
    fn what_is_seen_first_can_be_made_before() {
        let pointer = Concept::sample(Role::Wait).draw(&[32, 96]).unwrap();
        let mut picture = Picture::new(pointer, 48, Backdrop::Dark, false);
        assert!(picture.frames[0].get().is_none() && picture.snug[0].get().is_none());
        picture.prepare();
        assert!(picture.frames[0].get().is_some() && picture.snug[0].get().is_some());
        assert!(picture.frames[1].get().is_none(), "the rest wait");
        let same = picture.at(0).unwrap().id() == picture.at(0).unwrap().id();
        assert!(same, "and nothing is made twice");
        picture.paint(32, Backdrop::Light, true);
        assert!(picture.frames[0].get().is_none() && picture.snug[0].get().is_some());
    }
}
