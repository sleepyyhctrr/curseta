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

/// Segoe cannot be given away, so the other systems get the letters that Cromaleta has there.
pub fn text_font() -> Font {
    Font::with_name(if cfg!(windows) {
        "Segoe UI"
    } else {
        "Cromaleta Sans"
    })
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
pub(crate) fn decode_png(data: &[u8]) -> Option<Handle> {
    let (w, h, p) = pixels(data)?;
    Some(Handle::from_rgba(w, h, p))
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
}
