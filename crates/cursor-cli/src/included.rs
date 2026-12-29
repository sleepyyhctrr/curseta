//! Converts the approved source of an included pack, without installing it.
use std::fs;
use std::path::Path;

use cursor_core::collection::{FACE, FACES};
use cursor_core::{Frame, Image, Pack, Pointer, Role, read_limited, write};

use crate::{Outcome, SIZES};

const REQUIRED: [Role; 9] = [
    Role::Arrow,
    Role::Hand,
    Role::IBeam,
    Role::Wait,
    Role::AppStarting,
    Role::SizeNS,
    Role::SizeWE,
    Role::SizeNWSE,
    Role::SizeNESW,
];

pub(crate) fn convert(source: &Path, license: &Path, folder: &Path) -> Outcome {
    let mut packs = Pack::open(source)?;
    let [pack] = packs.as_mut_slice() else {
        return Err("select a source with exactly one pack".into());
    };
    for role in REQUIRED {
        if !pack.pointers.contains_key(&role) {
            return Err(format!("{} is missing {}", pack.info.name, role.name()).into());
        }
    }

    let license = read_limited(license, 256 * 1024 - 1)?;
    if std::str::from_utf8(&license)?.trim().is_empty() {
        return Err("the licence text is empty".into());
    }
    let picture = faces(pack)?;
    fs::create_dir(folder)?;
    for (role, pointer) in &pack.pointers {
        let pointer = keep_sizes(pointer)?;
        let ext = if pointer.is_animated() { "ani" } else { "cur" };
        fs::write(
            folder.join(format!("{}.{ext}", role.name())),
            write(&pointer)?,
        )?;
    }
    fs::write(folder.join("LICENSE"), license)?;
    fs::write(folder.join("faces.rgba"), picture)?;
    Ok(())
}

fn side(image: &Image) -> u32 {
    image.width().max(image.height())
}

fn keep_sizes(pointer: &Pointer) -> cursor_core::Result<Pointer> {
    let frames = pointer
        .frames()
        .iter()
        .map(|frame| {
            let mut images: Vec<_> = SIZES
                .iter()
                .filter_map(|&size| frame.images().iter().find(|image| side(image) == size))
                .cloned()
                .collect();
            // Some themes use a different size grid. Keep their native sizes.
            if images.is_empty() {
                images.extend_from_slice(frame.images());
            }
            Frame::new(images)
        })
        .collect::<cursor_core::Result<_>>()?;
    Pointer::animated(frames, pointer.steps().to_vec())
}

fn faces(pack: &Pack) -> Result<Vec<u8>, String> {
    let stride = FACE as usize * FACES.len();
    let mut strip = vec![0; stride * FACE as usize * 4];
    for (cell, role) in FACES.into_iter().enumerate() {
        let image = pack.pointers[&role]
            .at(0)
            .and_then(|frame| frame.images().iter().max_by_key(|image| side(image)))
            .ok_or_else(|| format!("{} has no image", role.name()))?;
        draw_face(image, cell, stride, &mut strip)
            .ok_or_else(|| format!("the first image of {} is empty", role.name()))?;
    }
    Ok(strip)
}

fn draw_face(image: &Image, cell: usize, stride: usize, strip: &mut [u8]) -> Option<()> {
    let width = image.width() as usize;
    let (mut left, mut top) = (width, image.height() as usize);
    let (mut right, mut bottom) = (0, 0);
    for (i, pixel) in image.pixels().as_chunks::<4>().0.iter().enumerate() {
        if pixel[3] != 0 {
            let (x, y) = (i % width, i / width);
            left = left.min(x);
            top = top.min(y);
            right = right.max(x + 1);
            bottom = bottom.max(y + 1);
        }
    }
    if right <= left || bottom <= top {
        return None;
    }
    let (w, h) = (right - left, bottom - top);
    let cap = FACE as usize - 8;
    // A theme that stops at 64 px looks as large as the others beside it.
    let native = side(image) as usize;
    let (mut to, mut from) = (native.max(FACE as usize), native);
    if w.max(h) * to > cap * from {
        (to, from) = (cap, w.max(h));
    }
    let (dw, dh) = ((w * to / from).max(1), (h * to / from).max(1));
    let x0 = cell * FACE as usize + (FACE as usize - dw) / 2;
    let y0 = (FACE as usize - dh) / 2;
    let pixels = image.pixels().as_chunks::<4>().0;
    for y in 0..dh {
        for x in 0..dw {
            let (yt, yb) = (y * h, (y + 1) * h);
            let (xl, xr) = (x * w, (x + 1) * w);
            let area = (w * h) as u64;
            let mut alpha = 0;
            let mut colours = [0; 3];
            // Box filter in premultiplied alpha so that the transparent border stays clean.
            for sy in yt / dh..yb.div_ceil(dh) {
                let dy = yb.min((sy + 1) * dh) - yt.max(sy * dh);
                for sx in xl / dw..xr.div_ceil(dw) {
                    let dx = xr.min((sx + 1) * dw) - xl.max(sx * dw);
                    let pixel = pixels[(top + sy) * width + left + sx];
                    let weight = u64::from(pixel[3]) * (dx * dy) as u64;
                    alpha += weight;
                    for (sum, component) in colours.iter_mut().zip(pixel) {
                        *sum += weight * u64::from(component);
                    }
                }
            }
            let to = ((y0 + y) * stride + x0 + x) * 4;
            for (out, sum) in strip[to..to + 3].iter_mut().zip(colours) {
                *out = (sum + alpha / 2).checked_div(alpha).unwrap_or_default() as u8;
            }
            strip[to + 3] = ((alpha + area / 2) / area) as u8;
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn faces_use_the_largest_original_at_its_native_scale() {
        let smaller = Image::new(96, 96, (0, 0), [255, 0, 0, 255].repeat(96 * 96)).unwrap();
        let mut pixels = vec![0; 128 * 128 * 4];
        pixels[0..8].copy_from_slice(&[0, 255, 0, 255].repeat(2));
        pixels[512..520].copy_from_slice(&[0, 255, 0, 255].repeat(2));
        let larger = Image::new(128, 128, (0, 0), pixels).unwrap();
        let pointer = Pointer::still(Frame::new(vec![smaller, larger]).unwrap());
        let pack = Pack {
            pointers: FACES
                .into_iter()
                .map(|role| (role, pointer.clone()))
                .collect(),
            ..Pack::default()
        };
        let strip = faces(&pack).unwrap();
        let visible: Vec<_> = strip
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|pixel| pixel[3] != 0)
            .collect();
        assert_eq!(visible.len(), 4 * FACES.len());
        assert!(visible.into_iter().all(|pixel| *pixel == [0, 255, 0, 255]));
    }

    #[test]
    fn a_smaller_original_fills_the_same_part_of_its_face() {
        let widths = [48, 96].map(|size: u32| {
            let mut pixels = vec![0; (size * size * 4) as usize];
            for x in 0..size / 2 {
                let at = (x * 4) as usize;
                pixels[at..at + 4].copy_from_slice(&[9, 9, 9, 255]);
            }
            let image = Image::new(size, size, (0, 0), pixels).unwrap();
            let mut strip = vec![0; (FACE * FACE * 4) as usize];
            draw_face(&image, 0, FACE as usize, &mut strip).unwrap();
            let pixels = strip.as_chunks::<4>().0;
            pixels
                .chunks(FACE as usize)
                .map(|row| row.iter().filter(|p| p[3] != 0).count())
                .max()
        });
        assert_eq!(widths, [Some(48), Some(48)]);
    }
}
