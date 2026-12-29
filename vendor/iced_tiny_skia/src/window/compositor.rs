use crate::core::{Color, Rectangle, Size};
use crate::graphics::compositor::{self, Information};
use crate::graphics::damage;
use crate::graphics::error::{self, Error};
use crate::graphics::{self, Shell, Viewport};
use crate::{Layer, Renderer, Settings};

use std::collections::VecDeque;
use std::num::NonZeroU32;

pub struct Compositor {
    context: softbuffer::Context<Box<dyn compositor::Display>>,
    settings: Settings,
}

pub struct Surface {
    window: softbuffer::Surface<
        Box<dyn compositor::Display>,
        Box<dyn compositor::Window>,
    >,
    clip_mask: tiny_skia::Mask,
    layer_stack: VecDeque<Vec<Layer>>,
    background_color: Color,
    max_age: u8,
}

impl crate::graphics::Compositor for Compositor {
    type Renderer = Renderer;
    type Surface = Surface;

    async fn with_backend(
        settings: graphics::Settings,
        display: impl compositor::Display,
        _compatible_window: impl compositor::Window,
        _shell: Shell,
        backend: Option<&str>,
    ) -> Result<Self, Error> {
        match backend {
            None | Some("tiny-skia") | Some("tiny_skia") => {
                Ok(new(settings.into(), display))
            }
            Some(backend) => Err(Error::GraphicsAdapterNotFound {
                backend: "tiny-skia",
                reason: error::Reason::DidNotMatch {
                    preferred_backend: backend.to_owned(),
                },
            }),
        }
    }

    fn create_renderer(&self) -> Self::Renderer {
        Renderer::new(
            self.settings.default_font,
            self.settings.default_text_size,
        )
    }

    fn create_surface<W: compositor::Window + Clone>(
        &mut self,
        window: W,
        width: u32,
        height: u32,
    ) -> Self::Surface {
        let window = softbuffer::Surface::new(
            &self.context,
            Box::new(window.clone()) as _,
        )
        .expect("Create softbuffer surface for window");

        let mut surface = Surface {
            window,
            clip_mask: tiny_skia::Mask::new(1, 1).expect("Create clip mask"),
            layer_stack: VecDeque::new(),
            background_color: Color::BLACK,
            max_age: 0,
        };

        if width > 0 && height > 0 {
            self.configure_surface(&mut surface, width, height);
        }

        surface
    }

    fn configure_surface(
        &mut self,
        surface: &mut Self::Surface,
        width: u32,
        height: u32,
    ) {
        surface
            .window
            .resize(
                NonZeroU32::new(width).expect("Non-zero width"),
                NonZeroU32::new(height).expect("Non-zero height"),
            )
            .expect("Resize surface");

        surface.clip_mask =
            tiny_skia::Mask::new(width, height).expect("Create clip mask");
        surface.layer_stack.clear();
    }

    fn information(&self) -> Information {
        Information {
            adapter: String::from("CPU"),
            backend: String::from("tiny-skia"),
        }
    }

    fn present(
        &mut self,
        renderer: &mut Self::Renderer,
        surface: &mut Self::Surface,
        viewport: &Viewport,
        background_color: Color,
        on_pre_present: impl FnOnce(),
    ) -> Result<(), compositor::SurfaceError> {
        present(
            renderer,
            surface,
            viewport,
            background_color,
            on_pre_present,
        )
    }

    fn screenshot(
        &mut self,
        renderer: &mut Self::Renderer,
        viewport: &Viewport,
        background_color: Color,
    ) -> Vec<u8> {
        screenshot(renderer, viewport, background_color)
    }
}

pub fn new(
    settings: Settings,
    display: impl compositor::Display,
) -> Compositor {
    #[allow(unsafe_code)]
    let context = softbuffer::Context::new(Box::new(display) as _)
        .expect("Create softbuffer context");

    Compositor { context, settings }
}

pub fn present(
    renderer: &mut Renderer,
    surface: &mut Surface,
    viewport: &Viewport,
    background_color: Color,
    on_pre_present: impl FnOnce(),
) -> Result<(), compositor::SurfaceError> {
    let physical_size = viewport.physical_size();

    let window = lasting_window(surface.window.window().as_ref());

    let mut buffer = surface
        .window
        .buffer_mut()
        .map_err(|_| compositor::SurfaceError::Lost)?;

    let last_layers = {
        let age = buffer.age();

        surface.max_age = surface.max_age.max(age);
        surface.layer_stack.truncate(surface.max_age as usize);

        if age > 0 {
            surface.layer_stack.get(age as usize - 1)
        } else {
            None
        }
    };

    let damage = last_layers
        .and_then(|last_layers| {
            (surface.background_color == background_color).then(|| {
                damage::diff(
                    last_layers,
                    renderer.layers(),
                    |layer| vec![layer.bounds],
                    Layer::damage,
                )
            })
        })
        .unwrap_or_else(|| vec![Rectangle::with_size(viewport.logical_size())]);

    let mut dirty = Vec::new();

    // PUNTEROLA: the shadows are drawn outside of the damage too.
    let spills = renderer
        .layers()
        .iter()
        .flat_map(|layer| &layer.quads)
        .any(|(quad, _)| quad.shadow.color.a > 0.0);

    if damage.is_empty() {
        if let Some(last_layers) = last_layers {
            surface.layer_stack.push_front(last_layers.clone());
        }
    } else {
        surface.layer_stack.push_front(renderer.layers().to_vec());
        surface.background_color = background_color;

        let damage = damage::group(
            damage,
            Rectangle::with_size(viewport.logical_size()),
        );

        // PUNTEROLA: remember what changes, to present only that.
        dirty.extend(damage.iter().filter_map(|region| {
            physical_region(*region * viewport.scale_factor(), physical_size)
        }));

        let mut pixels = tiny_skia::PixmapMut::from_bytes(
            bytemuck::cast_slice_mut(&mut buffer),
            physical_size.width,
            physical_size.height,
        )
        .expect("Create pixel map");

        renderer.draw(
            &mut pixels,
            &mut surface.clip_mask,
            viewport,
            &damage,
            background_color,
        );
    }

    on_pre_present();

    // PUNTEROLA: GDI keeps what was presented before, so only what changed has to be
    // sent, unless the system has lost a part of the window and asks for it. Without
    // changes everything is sent: winit may have answered to the system by itself and
    // asked for this redraw later, when Windows no longer tells what was lost.
    if dirty.is_empty() || spills || system_asks(window) {
        buffer.present()
    } else {
        buffer.present_with_damage(&dirty)
    }
    .map_err(|_| compositor::SurfaceError::Lost)
}

/// PUNTEROLA: the window, where what was presented is known to stay in it.
#[cfg(target_os = "windows")]
fn lasting_window(window: &dyn compositor::Window) -> Option<isize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    }
}

#[cfg(not(target_os = "windows"))]
fn lasting_window(_window: &dyn compositor::Window) -> Option<isize> {
    None
}

/// PUNTEROLA: whether Windows has a region of the window waiting to be painted.
/// A redraw that only the program asked for leaves none.
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
fn system_asks(window: Option<isize>) -> bool {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetUpdateRect(
            window: isize,
            rect: *mut core::ffi::c_void,
            erase: i32,
        ) -> i32;
    }

    // SAFETY: The window outlives its surface, and a null rectangle is allowed.
    window.is_none_or(|window| unsafe {
        GetUpdateRect(window, core::ptr::null_mut(), 0) != 0
    })
}

#[cfg(not(target_os = "windows"))]
fn system_asks(window: Option<isize>) -> bool {
    window.is_none()
}

/// PUNTEROLA: the whole pixels that a region touches, inside of the window.
fn physical_region(
    region: Rectangle,
    window: Size<u32>,
) -> Option<softbuffer::Rect> {
    let x = region.x.floor().max(0.0) as u32;
    let y = region.y.floor().max(0.0) as u32;
    let right = ((region.x + region.width).ceil() as u32).min(window.width);
    let bottom = ((region.y + region.height).ceil() as u32).min(window.height);

    Some(softbuffer::Rect {
        x,
        y,
        width: NonZeroU32::new(right.checked_sub(x)?)?,
        height: NonZeroU32::new(bottom.checked_sub(y)?)?,
    })
}

pub fn screenshot(
    renderer: &mut Renderer,
    viewport: &Viewport,
    background_color: Color,
) -> Vec<u8> {
    let size = viewport.physical_size();

    let mut offscreen_buffer: Vec<u32> =
        vec![0; size.width as usize * size.height as usize];

    let mut clip_mask = tiny_skia::Mask::new(size.width, size.height)
        .expect("Create clip mask");

    renderer.draw(
        &mut tiny_skia::PixmapMut::from_bytes(
            bytemuck::cast_slice_mut(&mut offscreen_buffer),
            size.width,
            size.height,
        )
        .expect("Create offscreen pixel map"),
        &mut clip_mask,
        viewport,
        &[Rectangle::with_size(Size::new(
            size.width as f32,
            size.height as f32,
        ))],
        background_color,
    );

    offscreen_buffer.iter().fold(
        Vec::with_capacity(offscreen_buffer.len() * 4),
        |mut acc, pixel| {
            const A_MASK: u32 = 0xFF_00_00_00;
            const R_MASK: u32 = 0x00_FF_00_00;
            const G_MASK: u32 = 0x00_00_FF_00;
            const B_MASK: u32 = 0x00_00_00_FF;

            let a = ((A_MASK & pixel) >> 24) as u8;
            let r = ((R_MASK & pixel) >> 16) as u8;
            let g = ((G_MASK & pixel) >> 8) as u8;
            let b = (B_MASK & pixel) as u8;

            acc.extend([r, g, b, a]);
            acc
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region(x: f32, y: f32, width: f32, height: f32) -> Option<[u32; 4]> {
        let region = Rectangle {
            x,
            y,
            width,
            height,
        };

        physical_region(region, Size::new(100, 50))
            .map(|rect| [rect.x, rect.y, rect.width.get(), rect.height.get()])
    }

    #[test]
    fn a_region_covers_every_pixel_that_it_touches() {
        assert_eq!(region(10.0, 5.0, 20.0, 10.0), Some([10, 5, 20, 10]));
        assert_eq!(region(10.9, 5.1, 20.2, 10.0), Some([10, 5, 22, 11]));
        assert_eq!(region(0.2, 0.2, 0.1, 0.1), Some([0, 0, 1, 1]));
    }

    #[test]
    fn a_region_never_leaves_the_window() {
        assert_eq!(region(-5.5, -1.0, 20.0, 10.0), Some([0, 0, 15, 9]));
        assert_eq!(region(90.5, 45.0, 90.0, 90.0), Some([90, 45, 10, 5]));
        assert_eq!(region(0.0, 0.0, 100.1, 50.1), Some([0, 0, 100, 50]));
        assert_eq!(region(200.0, 0.0, 10.0, 10.0), None);
        assert_eq!(region(-20.0, 0.0, 10.0, 10.0), None);
    }
}
