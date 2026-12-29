//! `XCursor`, the format of Linux: every frame at every size, one after the other, with premultiplied colours.

use std::collections::{BTreeMap, BTreeSet};

use crate::image::{Budget, Bytes};
use crate::{Error, Frame, Image, Pointer, Result, Step, limits};

const IMAGE: u32 = 0xfffd_0002;

pub fn read(data: &[u8]) -> Result<Pointer> {
    read_with(data, &mut Budget::default())
}

pub(crate) fn read_with(data: &[u8], budget: &mut Budget) -> Result<Pointer> {
    if data.len() > limits::FILE {
        return Err(Error::TooLarge("the file"));
    }
    let b = Bytes(data);
    if b.slice(0, 4)? != b"Xcur" {
        return Err(Error::Invalid("it is not an XCursor"));
    }
    let (header, count) = (b.u32(4)? as usize, b.u32(12)? as usize);
    if count > limits::FRAMES * limits::IMAGES {
        return Err(Error::TooLarge("the animation"));
    }

    let mut sizes: BTreeMap<u32, Vec<(Image, u32)>> = BTreeMap::new();
    for i in 0..count {
        let toc = header + i * 12;
        if b.u32(toc)? != IMAGE {
            continue;
        }
        let (nominal, at) = (b.u32(toc + 4)?, b.u32(toc + 8)? as usize);
        let field = |n: usize| b.u32(at + n * 4);
        if field(1)? != IMAGE || field(2)? != nominal {
            return Err(Error::Invalid("an image that is not where it says"));
        }
        let (width, height) = (field(4)?, field(5)?);
        // Windows cannot show the giant ones, and the others are enough.
        if width > limits::SIDE || height > limits::SIDE {
            continue;
        }
        budget.take(width, height)?;
        let raw = b.slice(at + field(0)? as usize, (width * height * 4) as usize)?;
        let pixels = raw.as_chunks::<4>().0.iter().flat_map(|p| {
            let plain = |c: u8| {
                if p[3] == 0 {
                    0
                } else {
                    ((u32::from(c) * 255 + u32::from(p[3]) / 2) / u32::from(p[3])).min(255) as u8
                }
            };
            [plain(p[2]), plain(p[1]), plain(p[0]), p[3]]
        });
        // Some themes aim one pixel past the edge.
        let hotspot = (
            field(6)?.min(width.saturating_sub(1)),
            field(7)?.min(height.saturating_sub(1)),
        );
        sizes.entry(nominal).or_default().push((
            Image::new(width, height, hotspot, pixels.collect())?,
            field(8)?,
        ));
    }
    // A size with fewer frames than the others would run out in the middle.
    let frames = sizes
        .values()
        .map(Vec::len)
        .max()
        .ok_or(Error::Invalid("no images"))?;
    sizes.retain(|_, images| images.len() == frames);
    let delays: Vec<u32> = sizes
        .values()
        .next()
        .map(|i| i.iter().map(|(_, ms)| *ms).collect())
        .unwrap_or_default();
    let mut moments: Vec<Vec<Image>> = (0..frames).map(|_| Vec::new()).collect();
    for images in sizes.into_values() {
        for (moment, (image, _)) in moments.iter_mut().zip(images) {
            moment.push(image);
        }
    }
    let frames = moments
        .into_iter()
        .map(Frame::new)
        .collect::<Result<Vec<_>>>()?;
    let steps = delays.iter().enumerate().map(|(frame, ms)| Step {
        frame,
        jiffies: (u64::from(*ms) * 60 / 1000).clamp(1, 3600) as u32,
    });
    let steps = steps.collect();
    Pointer::animated(frames, steps)
}

/// Writes every size of every step, with the colours premultiplied and the times in milliseconds.
pub fn write(pointer: &Pointer) -> Result<Vec<u8>> {
    // There is no order of frames here, so each step is written again. Steps that stay on a frame are one.
    let mut steps: Vec<(usize, u64)> = Vec::new();
    for step in pointer.steps() {
        match steps.last_mut() {
            Some((frame, jiffies)) if *frame == step.frame => *jiffies += u64::from(step.jiffies),
            _ => steps.push((step.frame, u64::from(step.jiffies))),
        }
    }
    if steps.len() > limits::FRAMES {
        return Err(Error::TooLarge("the animation"));
    }
    let nominal = |i: &Image| i.width().max(i.height());
    let images = pointer.frames().iter().flat_map(Frame::images);
    let sizes: BTreeSet<u32> = images.map(nominal).collect();
    let mut chunks = Vec::new();
    let mut length = 0;
    // The times of a size go together. A frame without it lends its closest one, or the animation would skip.
    for &size in &sizes {
        for &(frame, jiffies) in &steps {
            let images = pointer.frames().get(frame);
            let image = images
                .and_then(|f| {
                    let own = f.images().iter().find(|i| nominal(i) == size);
                    own.or_else(|| f.best(size))
                })
                .ok_or(Error::Invalid("a step shows a frame that does not exist"))?;
            // Rounded up, so that reading it gives the same sixtieths.
            let delay = if steps.len() == 1 {
                0
            } else {
                (jiffies.min(3600) * 1000).div_ceil(60) as u32
            };
            let chunk = chunk(size, image, delay);
            length += chunk.len();
            if length > limits::FILE {
                return Err(Error::TooLarge("the file"));
            }
            chunks.push((size, chunk));
        }
    }
    let mut out = b"Xcur".to_vec();
    push(&mut out, [16, 0x0001_0000, chunks.len() as u32]);
    let mut at = 16 + chunks.len() * 12;
    for (size, chunk) in &chunks {
        push(&mut out, [IMAGE, *size, at as u32]);
        at += chunk.len();
    }
    for (_, chunk) in chunks {
        out.extend(chunk);
    }
    Ok(out)
}

fn chunk(size: u32, image: &Image, delay: u32) -> Vec<u8> {
    let (x, y) = image.hotspot();
    let mut out = Vec::with_capacity(36 + image.pixels().len());
    push(&mut out, [36, IMAGE, size, 1]);
    push(&mut out, [image.width(), image.height(), x, y, delay]);
    for p in image.pixels().as_chunks::<4>().0 {
        let with = |c: u8| ((u32::from(c) * u32::from(p[3]) + 127) / 255) as u8;
        out.extend([with(p[2]), with(p[1]), with(p[0]), p[3]]);
    }
    out
}

fn push<const N: usize>(out: &mut Vec<u8>, numbers: [u32; N]) {
    out.extend(numbers.into_iter().flat_map(u32::to_le_bytes));
}
