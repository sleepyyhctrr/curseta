//! `XCursor`, the format of Linux: every frame at every size, one after the other, with premultiplied colours.

use std::collections::BTreeMap;

use crate::image::{Budget, Bytes};
use crate::{Error, Frame, Image, Pointer, Result, Step, limits};

const IMAGE: u32 = 0xfffd_0002;

pub fn read(data: &[u8]) -> Result<Pointer> {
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
    let mut budget = Budget::default();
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
