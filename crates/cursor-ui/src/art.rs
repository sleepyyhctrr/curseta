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

/// Pixels of one of our own pictures, or nothing if it were broken.
fn pixels(data: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(data))
        .read_info()
        .ok()?;
    let mut out = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut out).ok()?;
    (info.color_type == png::ColorType::Rgba).then_some((info.width, info.height, out))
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
