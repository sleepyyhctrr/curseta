//! `.cur`: an icon directory of type 2 that keeps the hotspot where an icon keeps its planes and bits.

use crate::image::{Budget, Bytes};
use crate::{Error, Frame, Image, Pointer, Result, limits};

const PNG: &[u8] = &[137, 80, 78, 71, 13, 10, 26, 10];

pub fn read(data: &[u8]) -> Result<Pointer> {
    read_with(data, &mut Budget::default())
}

pub(crate) fn read_with(data: &[u8], budget: &mut Budget) -> Result<Pointer> {
    if data.len() > limits::FILE {
        return Err(Error::TooLarge("the file"));
    }
    read_frame(data, false, budget).map(Pointer::still)
}

struct Entry {
    width: u32,
    height: u32,
    hotspot: (u32, u32),
    start: usize,
    len: usize,
}

/// Frames inside of an animation may be plain icons, which have no hotspot.
pub(crate) fn read_frame(data: &[u8], allow_icon: bool, budget: &mut Budget) -> Result<Frame> {
    let b = Bytes(data);
    let kind = b.u16(2)?;
    if b.u16(0)? != 0 || !(kind == 2 || allow_icon && kind == 1) {
        return Err(Error::Invalid("it is not a cursor"));
    }
    let count = usize::from(b.u16(4)?);
    if !(1..=limits::IMAGES).contains(&count) {
        return Err(Error::Invalid("a cursor needs 1 to 32 images"));
    }
    let directory = 6 + count * 16;
    let side = |v: u8| if v == 0 { 256 } else { u32::from(v) };
    let mut entries: Vec<Entry> = Vec::with_capacity(count);
    for i in 0..count {
        let e = b.slice(6 + i * 16, 16)?;
        let (width, height) = (side(e[0]), side(e[1]));
        let field = |at: usize| u32::from(u16::from_le_bytes([e[at], e[at + 1]]));
        let hotspot = if kind == 2 {
            (field(4), field(6))
        } else {
            (0, 0)
        };
        if hotspot.0 >= width || hotspot.1 >= height {
            return Err(Error::Hotspot {
                x: hotspot.0,
                y: hotspot.1,
                width,
                height,
            });
        }
        let len = u32::from_le_bytes([e[8], e[9], e[10], e[11]]) as usize;
        let start = u32::from_le_bytes([e[12], e[13], e[14], e[15]]) as usize;
        if len == 0 || start < directory || b.slice(start, len).is_err() {
            return Err(Error::Invalid("an image is out of the file"));
        }
        if entries
            .iter()
            .any(|o| start < o.start + o.len && o.start < start + len)
        {
            return Err(Error::Invalid("two images share their bytes"));
        }
        entries.push(Entry {
            width,
            height,
            hotspot,
            start,
            len,
        });
    }
    let mut images: Vec<(bool, Image)> = Vec::with_capacity(count);
    for e in &entries {
        let bytes = b.slice(e.start, e.len)?;
        let image = if bytes.starts_with(PNG) {
            read_png(bytes, e, budget)?
        } else {
            budget.take(e.width, e.height)?;
            read_dib(bytes, e)?
        };
        // Some packs repeat one drawing under several sizes. One is enough, better if it says the truth.
        let true_size = (image.width(), image.height()) == (e.width, e.height);
        let same = |i: &Image| (i.width(), i.height()) == (image.width(), image.height());
        match images.iter_mut().find(|(_, kept)| same(kept)) {
            Some(kept) if !kept.0 => *kept = (true_size, image),
            Some(_) => {}
            None => images.push((true_size, image)),
        }
    }
    Frame::new(images.into_iter().map(|(_, image)| image).collect())
}

/// What counts is the size of the PNG, as in Windows. The hotspot is measured in the one that the directory declares.
fn read_png(bytes: &[u8], e: &Entry, budget: &mut Budget) -> Result<Image> {
    let mut decoder = png::Decoder::new_with_limits(
        std::io::Cursor::new(bytes),
        png::Limits {
            bytes: 4 * 1024 * 1024,
        },
    );
    decoder.set_transformations(
        png::Transformations::normalize_to_color8() | png::Transformations::ALPHA,
    );
    let mut reader = decoder.read_info()?;
    let (width, height) = (reader.info().width, reader.info().height);
    if width > limits::SIDE || height > limits::SIDE {
        return Err(Error::TooLarge("the picture"));
    }
    budget.take(width, height)?;
    let mut raw = vec![
        0;
        reader
            .output_buffer_size()
            .ok_or(Error::TooLarge("the picture"))?
    ];
    let info = reader.next_frame(&mut raw)?;
    raw.truncate(info.buffer_size());
    let pixels = match info.color_type {
        png::ColorType::Rgba => raw,
        png::ColorType::GrayscaleAlpha => raw
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        _ => return Err(Error::Invalid("a PNG with other colours")),
    };
    let hotspot = (
        e.hotspot.0 * width / e.width,
        e.hotspot.1 * height / e.height,
    );
    Image::new(width, height, hotspot, pixels)
}

fn read_dib(d: &[u8], e: &Entry) -> Result<Image> {
    let b = Bytes(d);
    let header = b.u32(0)? as usize;
    let (width, height) = (e.width as usize, e.height as usize);
    let rows = b.u32(8)? as i32;
    let bits = usize::from(b.u16(14)?);
    if !matches!(header, 40 | 52 | 56 | 108 | 124)
        || b.u32(4)? != e.width
        || b.u16(12)? != 1
        || b.u32(16)? != 0
    {
        return Err(Error::Invalid("an unknown bitmap"));
    }
    // The colours come first and the mask after them, so it declares twice the height.
    if rows.unsigned_abs() != e.height * 2 || !matches!(bits, 1 | 4 | 8 | 24 | 32) {
        return Err(Error::Invalid("a bitmap with other size or colours"));
    }
    let used = b.u32(32)? as usize;
    let colours = match bits {
        1 | 4 | 8 if used == 0 => 1 << bits,
        1 | 4 | 8 if used <= 1 << bits => used,
        24 | 32 if used == 0 => 0,
        _ => return Err(Error::Invalid("a bitmap with too many colours")),
    };
    let (colour_row, mask_row) = ((width * bits).div_ceil(32) * 4, width.div_ceil(32) * 4);
    let palette = b.slice(header, colours * 4)?;
    // The size that the header declares is not looked at: the pointers of Windows itself declare half of it.
    let picture = b.slice(header + colours * 4, colour_row * height)?;
    let mask = b.slice(
        header + colours * 4 + colour_row * height,
        mask_row * height,
    )?;

    let mut pixels = Vec::with_capacity(width * height * 4);
    let (mut any_alpha, mut inverts) = (false, false);
    for y in 0..height {
        let row = if rows < 0 { y } else { height - 1 - y };
        let colour = &picture[row * colour_row..][..colour_row];
        let masks = &mask[row * mask_row..][..mask_row];
        for x in 0..width {
            let hidden = masks[x / 8] & (0x80 >> (x % 8)) != 0;
            let solid = if hidden { 0 } else { 255 };
            let pixel = match bits {
                32 => {
                    let p = &colour[x * 4..][..4];
                    any_alpha |= p[3] != 0;
                    [p[2], p[1], p[0], p[3]]
                }
                24 => {
                    let p = &colour[x * 3..][..3];
                    [p[2], p[1], p[0], solid]
                }
                _ => {
                    let shift = 8 - bits - (x * bits) % 8;
                    let index = usize::from(colour[x * bits / 8] >> shift) & ((1 << bits) - 1);
                    let p = palette
                        .get(index * 4..index * 4 + 4)
                        .ok_or(Error::Invalid("a colour out of the palette"))?;
                    // The classic pixel that inverts the screen. A picture cannot, so it is drawn in black and told:
                    // made transparent, the text pointer would vanish.
                    if bits == 1 && hidden && p[..3] != [0, 0, 0] {
                        inverts = true;
                        [0, 0, 0, 255]
                    } else if hidden {
                        [0; 4]
                    } else {
                        [p[2], p[1], p[0], 255]
                    }
                }
            };
            pixels.extend_from_slice(&pixel);
        }
    }
    // Old programs leave the transparency empty and only write the mask.
    if bits == 32 && !any_alpha {
        for y in 0..height {
            let row = if rows < 0 { y } else { height - 1 - y };
            for x in 0..width {
                let hidden = mask[row * mask_row + x / 8] & (0x80 >> (x % 8)) != 0;
                pixels[(y * width + x) * 4 + 3] = if hidden { 0 } else { 255 };
            }
        }
    }
    let mut image = Image::new(e.width, e.height, e.hotspot, pixels)?;
    image.inverts = inverts;
    Ok(image)
}

pub fn write(pointer: &Pointer) -> Result<Vec<u8>> {
    if pointer.is_animated() {
        return Err(Error::Invalid("a .cur cannot move"));
    }
    write_frame(
        pointer
            .frames()
            .first()
            .ok_or(Error::Invalid("no frames"))?,
    )
}

pub(crate) fn write_frame(frame: &Frame) -> Result<Vec<u8>> {
    let bodies = frame
        .images()
        .iter()
        .map(encode)
        .collect::<Result<Vec<_>>>()?;
    let mut out = Vec::new();
    for v in [0, 2, bodies.len() as u16] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    let mut offset = 6 + 16 * bodies.len();
    for (image, body) in frame.images().iter().zip(&bodies) {
        // 256 does not fit in a byte and is written as zero.
        out.extend_from_slice(&[image.width() as u8, image.height() as u8, 0, 0]);
        out.extend_from_slice(&(image.hotspot().0 as u16).to_le_bytes());
        out.extend_from_slice(&(image.hotspot().1 as u16).to_le_bytes());
        out.extend_from_slice(&(body.len() as u32).to_le_bytes());
        out.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += body.len();
    }
    bodies.iter().for_each(|body| out.extend_from_slice(body));
    if out.len() > limits::FILE {
        Err(Error::TooLarge("the file"))
    } else {
        Ok(out)
    }
}

/// Bitmaps up to 255, because every version of Windows takes them, and PNG only for the largest.
fn encode(image: &Image) -> Result<Vec<u8>> {
    if image.width() == 256 || image.height() == 256 {
        return png_bytes(image);
    }
    let (width, height) = (image.width() as usize, image.height() as usize);
    let mask_row = width.div_ceil(32) * 4;
    let size = (width * 4 + mask_row) * height;
    let mut out = Vec::with_capacity(40 + size);
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&image.width().to_le_bytes());
    out.extend_from_slice(&(image.height() * 2).to_le_bytes());
    out.extend_from_slice(&[1, 0, 32, 0, 0, 0, 0, 0]);
    out.extend_from_slice(&(size as u32).to_le_bytes());
    out.extend_from_slice(&[0; 16]);
    let rows = || image.pixels().chunks_exact(width * 4).rev();
    for p in rows().flat_map(|row| row.as_chunks::<4>().0) {
        out.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
    }
    for row in rows() {
        let mut bits = vec![0u8; mask_row];
        for (x, p) in row.as_chunks::<4>().0.iter().enumerate() {
            if p[3] == 0 {
                bits[x / 8] |= 0x80 >> (x % 8);
            }
        }
        out.extend_from_slice(&bits);
    }
    Ok(out)
}

/// The image as a PNG, which is also useful to show it or to save it.
pub fn png_bytes(image: &Image) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, image.width(), image.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(image.pixels())?;
    writer.finish()?;
    Ok(out)
}
