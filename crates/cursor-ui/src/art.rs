//! The marks and the letters that come with the application. The signs and Cromaleta Sans are those of Cromaleta.

use std::borrow::Cow;
use std::sync::OnceLock;

use iced::Font;
use iced::widget::image::Handle;

const PUNTEROLA: &[u8] = include_bytes!("../assets/punterola.png");
const NIRELA: &[u8] = include_bytes!("../assets/nirela.png");

pub fn fonts() -> Vec<Cow<'static, [u8]>> {
    let mut fonts: Vec<Cow<'static, [u8]>> =
        vec![include_bytes!("../assets/CromaletaIcons.ttf").into()];
    if !cfg!(windows) {
        fonts.push(include_bytes!("../assets/CromaletaSans-Regular.ttf").into());
        fonts.push(include_bytes!("../assets/CromaletaSans-SemiBold.ttf").into());
    }
    fonts
}

use crate::Lang;

/// Segoe cannot be given away, so the other systems get the letters that Cromaleta has there.
pub fn text_font() -> Font {
    Font::with_name(if cfg!(windows) {
        "Segoe UI"
    } else {
        "Cromaleta Sans"
    })
}

/// Picks the system font for each script without bundling extra fonts or loading CJK unless needed.
pub fn text_font_for(lang: Lang) -> Font {
    if cfg!(windows) {
        match lang {
            Lang::ZhHans => Font::with_name("Microsoft YaHei UI"),
            Lang::ZhHant => Font::with_name("Microsoft JhengHei UI"),
            Lang::Ja => Font::with_name("Yu Gothic UI"),
            Lang::Ko => Font::with_name("Malgun Gothic"),
            _ => Font::with_name("Segoe UI"),
        }
    } else {
        match lang {
            Lang::ZhHans => Font::with_name("Noto Sans CJK SC"),
            Lang::ZhHant => Font::with_name("Noto Sans CJK TC"),
            Lang::Ja => Font::with_name("Noto Sans CJK JP"),
            Lang::Ko => Font::with_name("Noto Sans CJK KR"),
            #[cfg(not(windows))]
            Lang::Ru => cyrillic(),
            _ => Font::with_name("Cromaleta Sans"),
        }
    }
}

/// Cromaleta Sans has no Cyrillic, and what the system puts in its place may have serifs. Looked for once, in Russian only.
#[cfg(not(windows))]
fn cyrillic() -> Font {
    static NAME: std::sync::OnceLock<&str> = std::sync::OnceLock::new();
    Font::with_name(NAME.get_or_init(|| {
        let Ok(mut fonts) = iced::advanced::graphics::text::font_system().write() else {
            return "Cromaleta Sans";
        };
        let faces = fonts.raw().db();
        [
            "Noto Sans",
            "Adwaita Sans",
            "Ubuntu",
            "Cantarell",
            "Open Sans",
            "DejaVu Sans",
            "Liberation Sans",
        ]
        .into_iter()
        .find(|name| {
            faces
                .faces()
                .any(|face| face.families.iter().any(|(family, _)| family == name))
        })
        .unwrap_or("Cromaleta Sans")
    }))
}

/// Pixels of a PNG picture, or nothing if it were broken.
fn pixels(data: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(data));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let info = reader.info();
    if info.width == 0 || info.height == 0 || info.width > 2048 || info.height > 512 {
        return None;
    }
    let mut buf = vec![0; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut buf).ok()?;
    let pixels = &buf[..frame.buffer_size()];
    let rgba = match frame.color_type {
        png::ColorType::Rgba => pixels.to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity((frame.width * frame.height * 4) as usize);
            for &[r, g, b] in pixels.as_chunks::<3>().0 {
                out.extend_from_slice(&[r, g, b, 255]);
            }
            out
        }
        png::ColorType::GrayscaleAlpha => {
            let mut out = Vec::with_capacity((frame.width * frame.height * 4) as usize);
            for &[g, a] in pixels.as_chunks::<2>().0 {
                out.extend_from_slice(&[g, g, g, a]);
            }
            out
        }
        png::ColorType::Grayscale => {
            let mut out = Vec::with_capacity((frame.width * frame.height * 4) as usize);
            for &g in pixels {
                out.extend_from_slice(&[g, g, g, 255]);
            }
            out
        }
        png::ColorType::Indexed => return None,
    };
    Some((frame.width, frame.height, rgba))
}
/// A cropped pointer with its grab point in `0..=1`.
pub(crate) type Face = (Handle, (f32, f32));

/// A decoded gallery preview strip and its five pointers. One with nothing to see is left out, or it would leave the
/// hand without a pointer.
#[derive(Clone, Debug)]
pub(crate) struct Faces {
    pub strip: Handle,
    pub each: [Option<Face>; cursor_core::collection::FACES.len()],
}

/// Less than this cannot be told from nothing.
const FAINT: u8 = 16;

/// Decodes a horizontal 5-pointer strip in the order of [`cursor_core::collection::FACES`].
pub(crate) fn decode_faces(data: &[u8]) -> Option<Faces> {
    let (w, h, rgba) = pixels(data)?;
    let count = cursor_core::collection::FACES.len() as u32;
    if h == 0 || w != h * count {
        return None;
    }
    let tile = h as usize;
    let stride = w as usize * 4;
    let strip = Handle::from_rgba(w, h, rgba.clone());
    let mut each: Vec<Option<Face>> = Vec::with_capacity(cursor_core::collection::FACES.len());
    for (slot, &role) in cursor_core::collection::FACES.iter().enumerate() {
        let mut crop = Vec::with_capacity(tile * tile * 4);
        let x0 = slot * tile * 4;
        for y in 0..tile {
            let start = y * stride + x0;
            crop.extend_from_slice(&rgba[start..start + tile * 4]);
        }
        let seen = crop.iter().skip(3).step_by(4).any(|alpha| *alpha >= FAINT);
        let grab = grab_point(&crop, tile, role);
        each.push(seen.then(|| (Handle::from_rgba(h, h, crop), grab)));
    }
    Some(Faces {
        strip,
        each: each.try_into().ok()?,
    })
}

/// Approximate grab point for a sample face: arrow left edge of its first opaque row,
/// hand center of that row, and the center for the remaining faces.
fn grab_point(rgba: &[u8], side: usize, role: cursor_core::Role) -> (f32, f32) {
    if !matches!(role, cursor_core::Role::Arrow | cursor_core::Role::Hand) || side == 0 {
        return (0.5, 0.5);
    }
    for y in 0..side {
        let row = &rgba[y * side * 4..(y + 1) * side * 4];
        let mut first = None;
        let mut last = 0usize;
        for x in 0..side {
            if row[x * 4 + 3] >= 128 {
                if first.is_none() {
                    first = Some(x);
                }
                last = x;
            }
        }
        if let Some(min_x) = first {
            let x = match role {
                cursor_core::Role::Arrow => min_x as f32 + 0.5,
                cursor_core::Role::Hand => (min_x + last) as f32 * 0.5 + 0.5,
                _ => unreachable!(),
            };
            return (x / side as f32, (y as f32 + 0.5) / side as f32);
        }
    }
    (0.5, 0.5)
}
fn picture(data: &[u8]) -> Handle {
    pixels(data).map_or_else(
        || Handle::from_rgba(1, 1, vec![0; 4]),
        |(w, h, p)| Handle::from_rgba(w, h, p),
    )
}
pub fn punterola() -> Handle {
    static KEPT: OnceLock<Handle> = OnceLock::new();
    KEPT.get_or_init(|| picture(PUNTEROLA)).clone()
}
pub fn nirela() -> Handle {
    static KEPT: OnceLock<Handle> = OnceLock::new();
    KEPT.get_or_init(|| picture(NIRELA)).clone()
}
pub fn window_icon() -> Option<iced::window::Icon> {
    let (width, height, data) = pixels(PUNTEROLA)?;
    iced::window::icon::from_rgba(data, width, height).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn our_own_pictures_can_be_read() {
        assert!(pixels(PUNTEROLA).is_some() && pixels(NIRELA).is_some() && window_icon().is_some());
    }

    #[test]
    #[allow(clippy::unwrap_used, clippy::expect_used)]
    fn decode_faces_crops_five_tiles_and_finds_grab_points() {
        use cursor_core::collection::{FACE, FACES};
        let side = FACE as usize;
        let width = side * FACES.len();
        let mut rgba = vec![0u8; width * side * 4];
        let put = |buf: &mut [u8], slot: usize, x: usize, y: usize, a: u8| {
            let i = (y * width + slot * side + x) * 4;
            buf[i..i + 4].copy_from_slice(&[255, 255, 255, a]);
        };
        // Arrow: row 3 has faint alpha (ignored) and opaque pixels 10..=14.
        put(&mut rgba, 0, 5, 2, 127);
        for x in 10..=14 {
            put(&mut rgba, 0, x, 3, 200);
        }
        // Hand: row 5 has opaque pixels 20..=24.
        for x in 20..=24 {
            put(&mut rgba, 1, x, 5, 255);
        }
        // Other slots have opaque pixels off-center, yet must stay (0.5, 0.5). The fourth one has nothing to see.
        put(&mut rgba, 3, 2, 2, 1);
        for slot in [2, 4] {
            put(&mut rgba, slot, 2, 2, 255);
        }

        let mut data = Vec::new();
        let mut enc = png::Encoder::new(&mut data, width as u32, side as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(&rgba).unwrap();

        let faces = decode_faces(&data).expect("valid 5-face strip");
        let grabs = faces.each.map(|face| face.map(|(_, grab)| grab));
        let side = FACE as f32;
        assert_eq!(
            grabs,
            [
                Some((10.5 / side, 3.5 / side)),
                Some((22.5 / side, 5.5 / side)),
                Some((0.5, 0.5)),
                None,
                Some((0.5, 0.5)),
            ]
        );
        assert!(decode_faces(PUNTEROLA).is_none());
    }
}
