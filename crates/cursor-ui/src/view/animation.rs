//! Redraws the moving preview from its cached images without rebuilding the view.

use std::time::{Duration, Instant};

use cursor_core::Role;
use iced::advanced::Renderer as _;
use iced::advanced::image::Renderer as _;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer};
use iced::{Event, Fill, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse, window};

use super::Piece;
use crate::{Message, art::Faces, picture::Picture};

const TRY_ON_SIDE: f32 = 32.0;

pub(super) fn try_on<'a>(child: impl Into<Piece<'a>>, faces: Option<&'a Faces>) -> Piece<'a> {
    iced::Element::new(TryOn {
        child: child.into(),
        faces,
    })
}

struct TryOn<'a> {
    child: Piece<'a>,
    faces: Option<&'a Faces>,
}

#[derive(Default)]
struct TryOnState {
    last: Option<Point>,
    unfocused: bool,
}

impl TryOn<'_> {
    fn active(
        &self,
        bounds: Rectangle,
        viewport: &Rectangle,
        cursor: mouse::Cursor,
        unfocused: bool,
    ) -> Option<(Point, Rectangle)> {
        if unfocused || self.faces.is_none() {
            return None;
        }
        let clip = bounds.intersection(viewport)?;
        let at = cursor.position_over(clip)?;
        Some((at, clip))
    }
}

impl Widget<Message, Theme, Renderer> for TryOn<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<TryOnState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(TryOnState::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.child)]
    }

    fn diff(&self, tree: &mut Tree) {
        if self.faces.is_none() {
            tree.state.downcast_mut::<TryOnState>().last = None;
        }
        tree.diff_children(std::slice::from_ref(&self.child));
    }

    fn size(&self) -> Size<Length> {
        self.child.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.child.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.child
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.child
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<TryOnState>();
        let mut redraw = false;
        match event {
            Event::Window(window::Event::Unfocused) => {
                state.unfocused = true;
                redraw = state.last.take().is_some();
            }
            Event::Window(window::Event::Focused) => {
                state.unfocused = false;
                let now = self
                    .active(layout.bounds(), viewport, cursor, false)
                    .map(|(at, _)| at);
                redraw = state.last != now;
                state.last = now;
            }
            Event::Mouse(mouse::Event::CursorLeft) => {
                redraw = state.last.take().is_some();
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                state.unfocused = false;
                let now = self
                    .active(layout.bounds(), viewport, cursor, false)
                    .map(|(at, _)| at);
                redraw = state.last != now;
                state.last = now;
            }
            Event::Mouse(mouse::Event::WheelScrolled { .. }) => {
                let now = self
                    .active(layout.bounds(), viewport, cursor, state.unfocused)
                    .map(|(at, _)| at);
                redraw = state.last != now;
                state.last = now;
            }
            _ => {}
        }
        if redraw {
            shell.request_redraw();
        }
        self.child.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let unfocused = tree.state.downcast_ref::<TryOnState>().unfocused;
        if self
            .active(layout.bounds(), viewport, cursor, unfocused)
            .is_some()
        {
            return mouse::Interaction::Hidden;
        }
        self.child.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.child.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
        let unfocused = tree.state.downcast_ref::<TryOnState>().unfocused;
        let bounds = layout.bounds();
        let (Some(faces), Some((at, clip))) =
            (self.faces, self.active(bounds, viewport, cursor, unfocused))
        else {
            return;
        };
        let count = faces.each.len();
        let width = bounds.width.max(1.0);
        let slot = (((at.x - bounds.x) / width) * count as f32)
            .floor()
            .clamp(0.0, (count - 1) as f32) as usize;
        let (handle, (hx, hy)) = &faces.each[slot];
        let dest = Rectangle::new(
            Point::new(at.x - hx * TRY_ON_SIDE, at.y - hy * TRY_ON_SIDE),
            Size::new(TRY_ON_SIDE, TRY_ON_SIDE),
        );
        renderer.with_layer(clip, |renderer| {
            renderer.draw_image(iced::advanced::image::Image::new(handle), dest, clip);
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.child.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use iced::widget::image::Handle;
    use iced::widget::space;

    fn sample_faces() -> Faces {
        let blank = || Handle::from_rgba(1, 1, vec![0; 4]);
        Faces {
            strip: blank(),
            each: [
                (blank(), (0.1, 0.1)),
                (blank(), (0.5, 0.1)),
                (blank(), (0.5, 0.5)),
                (blank(), (0.5, 0.5)),
                (blank(), (0.5, 0.5)),
            ],
        }
    }

    struct NoClipboard;
    impl Clipboard for NoClipboard {
        fn read(&self, _: iced::advanced::clipboard::Kind) -> Option<String> {
            None
        }
        fn write(&mut self, _: iced::advanced::clipboard::Kind, _: String) {}
    }

    #[test]
    fn try_on_hides_cursor_only_inside_visible_sample_and_never_publishes() {
        let faces = sample_faces();
        let mut widget = TryOn {
            child: space().width(200).height(80).into(),
            faces: Some(&faces),
        };
        let mut tree = Tree::new(&widget as &dyn Widget<Message, Theme, Renderer>);
        let node = layout::Node::new(Size::new(200.0, 80.0));
        let layout = Layout::new(&node);
        let viewport = Rectangle::new(Point::ORIGIN, Size::new(200.0, 80.0));
        let renderer = Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let inside = mouse::Cursor::Available(Point::new(40.0, 40.0));
        let outside = mouse::Cursor::Available(Point::new(250.0, 40.0));

        // Inside visible bounds: Hidden.
        assert_eq!(
            widget.mouse_interaction(&tree, layout, inside, &viewport, &renderer),
            mouse::Interaction::Hidden
        );
        // Outside sample bounds: not Hidden.
        assert_ne!(
            widget.mouse_interaction(&tree, layout, outside, &viewport, &renderer),
            mouse::Interaction::Hidden
        );
        // Scrolled out of viewport: not Hidden.
        let scrolled_away = Rectangle::new(Point::new(0.0, 100.0), Size::new(200.0, 80.0));
        assert_ne!(
            widget.mouse_interaction(&tree, layout, inside, &scrolled_away, &renderer),
            mouse::Interaction::Hidden
        );

        // Moving inside requests redraw and publishes zero messages.
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        let mut clipboard = NoClipboard;
        widget.update(
            &mut tree,
            &Event::Mouse(mouse::Event::CursorMoved {
                position: Point::new(40.0, 40.0),
            }),
            layout,
            inside,
            &renderer,
            &mut clipboard,
            &mut shell,
            &viewport,
        );
        assert_eq!(shell.redraw_request(), window::RedrawRequest::NextFrame);
        assert!(messages.is_empty());

        // Same point again does not request another redraw.
        let mut shell = Shell::new(&mut messages);
        widget.update(
            &mut tree,
            &Event::Mouse(mouse::Event::CursorMoved {
                position: Point::new(40.0, 40.0),
            }),
            layout,
            inside,
            &renderer,
            &mut clipboard,
            &mut shell,
            &viewport,
        );
        assert_eq!(shell.redraw_request(), window::RedrawRequest::Wait);
        assert!(messages.is_empty());

        // Leaving window (Unfocused) restores cursor and requests redraw.
        let mut shell = Shell::new(&mut messages);
        widget.update(
            &mut tree,
            &Event::Window(window::Event::Unfocused),
            layout,
            inside,
            &renderer,
            &mut clipboard,
            &mut shell,
            &viewport,
        );
        assert_eq!(shell.redraw_request(), window::RedrawRequest::NextFrame);
        assert!(messages.is_empty());
        assert_ne!(
            widget.mouse_interaction(&tree, layout, inside, &viewport, &renderer),
            mouse::Interaction::Hidden
        );

        // Refocusing + CursorLeft restores cursor.
        let mut shell = Shell::new(&mut messages);
        widget.update(
            &mut tree,
            &Event::Window(window::Event::Focused),
            layout,
            inside,
            &renderer,
            &mut clipboard,
            &mut shell,
            &viewport,
        );
        assert_eq!(
            widget.mouse_interaction(&tree, layout, inside, &viewport, &renderer),
            mouse::Interaction::Hidden
        );
        let mut shell = Shell::new(&mut messages);
        widget.update(
            &mut tree,
            &Event::Mouse(mouse::Event::CursorLeft),
            layout,
            mouse::Cursor::Unavailable,
            &renderer,
            &mut clipboard,
            &mut shell,
            &viewport,
        );
        assert_eq!(shell.redraw_request(), window::RedrawRequest::NextFrame);
        assert_ne!(
            widget.mouse_interaction(
                &tree,
                layout,
                mouse::Cursor::Unavailable,
                &viewport,
                &renderer
            ),
            mouse::Interaction::Hidden
        );

        // Without faces, cursor is never hidden.
        let no_faces = TryOn {
            child: space().width(200).height(80).into(),
            faces: None,
        };
        let tree_none = Tree::new(&no_faces as &dyn Widget<Message, Theme, Renderer>);
        assert_ne!(
            no_faces.mouse_interaction(&tree_none, layout, inside, &viewport, &renderer),
            mouse::Interaction::Hidden
        );
    }
}
