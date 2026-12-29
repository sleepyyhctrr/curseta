//! Redraws the moving preview from its cached images without rebuilding the view.

use std::time::{Duration, Instant};

use cursor_core::Role;
use iced::advanced::image::Renderer as _;
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, renderer};
use iced::{Event, Fill, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse, window};

use super::Piece;
use crate::{Message, picture::Picture};

pub(super) enum Fit {
    Tile,
    Snug,
    Loose(Point),
}

pub(super) fn preview(
    picture: &Picture,
    role: Role,
    moving: bool,
    side: f32,
    fit: Fit,
) -> Piece<'_> {
    iced::Element::new(Preview {
        picture,
        role,
        moving,
        side,
        fit,
    })
}

struct Preview<'a> {
    picture: &'a Picture,
    role: Role,
    moving: bool,
    side: f32,
    fit: Fit,
}

#[derive(Default)]
struct Clock {
    role: Option<Role>,
    start: Option<Instant>,
    next: Option<Instant>,
    frame: u64,
}

impl Widget<Message, Theme, Renderer> for Preview<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Clock>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Clock::default())
    }

    fn diff(&self, tree: &mut Tree) {
        let clock = tree.state.downcast_mut::<Clock>();
        if !self.moving || clock.role != Some(self.role) {
            *clock = Clock::default();
        }
    }

    fn size(&self) -> Size<Length> {
        match self.fit {
            Fit::Loose(_) => Size::new(Fill, Fill),
            _ => Size::new(self.side.into(), self.side.into()),
        }
    }

    fn layout(&mut self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        let size = self.size();
        layout::Node::new(limits.resolve(size.width, size.height, Size::ZERO))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return;
        };
        if !self.moving || !viewport.intersects(&layout.bounds()) {
            return;
        }

        let clock = tree.state.downcast_mut::<Clock>();
        clock.role = Some(self.role);
        let start = *clock.start.get_or_insert(*now);
        if clock.next.is_none_or(|next| *now >= next) {
            clock.frame = now.saturating_duration_since(start).as_millis() as u64;
            clock.next = self
                .picture
                .next_change(clock.frame)
                .and_then(|ms| start.checked_add(Duration::from_millis(ms)));
        }
        if let Some(next) = clock.next {
            shell.request_redraw_at(next);
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let frame = tree.state.downcast_ref::<Clock>().frame;
        let mut bounds = layout.bounds();
        let handle = match self.fit {
            Fit::Tile => self.picture.at(frame),
            Fit::Snug => self.picture.snug(frame),
            Fit::Loose(at) => self.picture.loose(frame).map(|(handle, (x, y))| {
                bounds = Rectangle::new(
                    bounds.position() + Vector::new(at.x - x * self.side, at.y - y * self.side),
                    Size::new(self.side, self.side),
                );
                handle
            }),
        };
        if let Some(handle) = handle {
            renderer.draw_image(iced::advanced::image::Image::new(handle), bounds, *viewport);
        }
    }
}
