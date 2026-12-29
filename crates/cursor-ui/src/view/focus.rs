//! Keyboard support for the controls Iced only activates with a pointer.

use iced::advanced::widget::operation::{self, Focusable, Outcome, Scrollable};
use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer};
use iced::keyboard::{self, Key, key::Named};
use iced::widget::button::Status;
use iced::widget::{Tooltip, scrollable};
use iced::{
    Color, Event, Length, Padding, Rectangle, Renderer, Size, Theme, Vector, mouse, window,
};

use super::Piece;
use crate::Message;

pub(super) fn button<'a>(content: impl Into<Piece<'a>>) -> Button<'a> {
    Button {
        inner: iced::widget::button(content),
        press: None,
    }
}

pub(super) struct Button<'a> {
    inner: iced::widget::Button<'a, Message>,
    press: Option<Message>,
}

impl<'a> Button<'a> {
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.inner = self.inner.padding(padding);
        self
    }

    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.inner = self.inner.width(width);
        self
    }

    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.inner = self.inner.height(height);
        self
    }

    pub fn style(
        mut self,
        style: impl Fn(&Theme, Status) -> iced::widget::button::Style + 'a,
    ) -> Self {
        self.inner = self.inner.style(style);
        self
    }

    pub fn on_press(self, message: Message) -> Self {
        self.on_press_maybe(Some(message))
    }

    pub fn on_press_maybe(mut self, message: Option<Message>) -> Self {
        self.inner = self.inner.on_press_maybe(message.clone());
        self.press = message;
        self
    }
}

impl<'a> From<Button<'a>> for Piece<'a> {
    fn from(button: Button<'a>) -> Self {
        if let Some(message) = button.press {
            control(button.inner, move |key, repeat| {
                activate(key, repeat, &message)
            })
        } else {
            button.inner.into()
        }
    }
}

pub(super) fn activate(key: Named, repeat: bool, message: &Message) -> Option<Message> {
    (!repeat && matches!(key, Named::Enter | Named::Space)).then(|| message.clone())
}

pub(super) fn control<'a>(
    child: impl Into<Piece<'a>>,
    key: impl Fn(Named, bool) -> Option<Message> + 'a,
) -> Piece<'a> {
    iced::Element::new(Control {
        child: child.into(),
        key,
    })
}

struct Control<'a, KeyAction> {
    child: Piece<'a>,
    key: KeyAction,
}

#[derive(Default)]
struct Focus(bool);

impl Focusable for Focus {
    fn is_focused(&self) -> bool {
        self.0
    }

    fn focus(&mut self) {
        self.0 = true;
    }

    fn unfocus(&mut self) {
        self.0 = false;
    }
}

impl<KeyAction: Fn(Named, bool) -> Option<Message>> Widget<Message, Theme, Renderer>
    for Control<'_, KeyAction>
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Focus>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Focus::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.child)]
    }

    fn diff(&self, tree: &mut Tree) {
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
        operation.focusable(None, layout.bounds(), tree.state.downcast_mut::<Focus>());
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
        let focused = tree.state.downcast_mut::<Focus>();
        if focused.0 {
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(_)) => {
                    focused.unfocus();
                    shell.request_redraw();
                }
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: Key::Named(key),
                    repeat,
                    modifiers,
                    ..
                }) if !modifiers.command() && !modifiers.alt() && !modifiers.shift() => {
                    if let Some(message) = (self.key)(*key, *repeat) {
                        shell.publish(message);
                        shell.capture_event();
                        return;
                    }
                    // A held activation key should never fall through to a page shortcut.
                    if matches!(key, Named::Enter | Named::Space) {
                        shell.capture_event();
                        return;
                    }
                }
                _ => {}
            }
        }
        let cursor = if matches!(event, Event::Keyboard(_)) {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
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
        let bounds = layout.bounds();
        if tree.state.downcast_ref::<Focus>().0 && viewport.intersects(&bounds) {
            use iced::advanced::Renderer as _;
            renderer.with_layer(*viewport, |renderer| {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds,
                        border: iced::border::rounded(8)
                            .width(2)
                            .color(theme.palette().text),
                        ..renderer::Quad::default()
                    },
                    Color::TRANSPARENT,
                );
            });
        }
    }
}

/// A hint that also opens when its control is reached with the keyboard.
pub(super) fn hinted(tip: Tooltip<'_, Message>) -> Piece<'_> {
    iced::Element::new(Hinted { tip })
}

struct Hinted<'a> {
    tip: Tooltip<'a, Message>,
}

impl Widget<Message, Theme, Renderer> for Hinted<'_> {
    fn tag(&self) -> tree::Tag {
        self.tip.tag()
    }

    fn state(&self) -> tree::State {
        self.tip.state()
    }

    fn children(&self) -> Vec<Tree> {
        self.tip.children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.tip.diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.tip.size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.tip.size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.tip.layout(tree, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.tip.operate(tree, layout, renderer, operation);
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
        let focused = tree.children.first().is_some_and(|child| {
            child.tag == tree::Tag::of::<Focus>() && child.state.downcast_ref::<Focus>().0
        });
        // The hint only asks where the hand is. With the focus here, it is told that it is over the control. Clicks
        // keep their real place, so they cannot press it.
        let looking = matches!(
            event,
            Event::Window(window::Event::RedrawRequested(_))
                | Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft)
        );
        let shown = layout.bounds().intersection(viewport);
        let cursor = match shown {
            Some(shown) if focused && looking => mouse::Cursor::Available(shown.center()),
            _ => cursor,
        };
        self.tip.update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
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
        self.tip
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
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
        self.tip
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.tip
            .overlay(tree, layout, renderer, viewport, translation)
    }
}

pub(crate) fn search() -> iced::Task<Message> {
    iced::advanced::widget::operate(operation::focusable::unfocus::<()>())
        .discard()
        .chain(iced::widget::operation::focus(crate::SEARCH))
}

pub(crate) fn tab(back: bool) -> iced::Task<Message> {
    iced::advanced::widget::operate(Tab {
        back,
        count: operation::focusable::Count::default(),
    })
    .discard()
}

struct Tab {
    back: bool,
    count: operation::focusable::Count,
}

impl Operation for Tab {
    fn traverse(&mut self, children: &mut dyn FnMut(&mut dyn Operation)) {
        children(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        if state.is_focused() {
            self.count.focused = Some(self.count.total);
        }
        self.count.total += 1;
    }

    fn finish(&self) -> Outcome<()> {
        let total = self.count.total;
        if total == 0 {
            return Outcome::None;
        }
        let index = match (self.count.focused, self.back) {
            (Some(current), false) => (current + 1) % total,
            (Some(current), true) => (current + total - 1) % total,
            (None, false) => 0,
            (None, true) => total - 1,
        };
        Outcome::Chain(Box::new(Place {
            index,
            current: 0,
            scroll: None,
            pending: None,
            reveal: None,
        }))
    }
}

#[derive(Clone)]
struct Scroll {
    id: Id,
    bounds: Rectangle,
    translation: Vector,
}

struct Place {
    index: usize,
    current: usize,
    scroll: Option<Scroll>,
    pending: Option<Scroll>,
    reveal: Option<(Id, f32)>,
}

impl Operation for Place {
    fn traverse(&mut self, children: &mut dyn FnMut(&mut dyn Operation)) {
        let previous = self.scroll.clone();
        if let Some(scroll) = self.pending.take() {
            self.scroll = Some(scroll);
        }
        children(self);
        self.scroll = previous;
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        _: Rectangle,
        translation: Vector,
        _: &mut dyn Scrollable,
    ) {
        self.pending = id.cloned().map(|id| Scroll {
            id,
            bounds,
            translation,
        });
    }

    fn focusable(&mut self, _: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        if self.current == self.index {
            state.focus();
            if let Some(scroll) = &self.scroll {
                let top = bounds.y - scroll.bounds.y;
                let bottom = top + bounds.height - scroll.bounds.height;
                let visible = scroll.translation.y;
                let offset = visible.max(bottom).min(top).max(0.0);
                if visible != offset {
                    self.reveal = Some((scroll.id.clone(), offset));
                }
            }
        } else {
            state.unfocus();
        }
        self.current += 1;
    }

    fn finish(&self) -> Outcome<()> {
        match &self.reveal {
            Some((id, offset)) => Outcome::Chain(Box::new(operation::scrollable::scroll_to(
                id.clone(),
                scrollable::AbsoluteOffset {
                    x: None,
                    y: Some(*offset),
                },
            ))),
            None => Outcome::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::widget::{space, tooltip};

    #[test]
    fn a_hint_opens_with_the_focus_and_does_not_press() {
        struct NoClipboard;
        impl Clipboard for NoClipboard {
            fn read(&self, _: iced::advanced::clipboard::Kind) -> Option<String> {
                None
            }
            fn write(&mut self, _: iced::advanced::clipboard::Kind, _: String) {}
        }
        let renderer = Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let face = button(space().width(30).height(30)).on_press(Message::Quiet);
        let mut hint = hinted(tooltip(face, "Ámbar", tooltip::Position::Top));
        let mut tree = Tree::new(&hint);
        let viewport = Rectangle::with_size(Size::new(200.0, 200.0));
        let limits = layout::Limits::new(Size::ZERO, viewport.size());
        let node = hint.as_widget_mut().layout(&mut tree, &renderer, &limits);
        let mut messages = Vec::new();
        let mut open = |tree: &mut Tree, event: Event| {
            hint.as_widget_mut().update(
                tree,
                &event,
                Layout::new(&node),
                mouse::Cursor::Available(iced::Point::new(150.0, 150.0)),
                &renderer,
                &mut NoClipboard,
                &mut Shell::new(&mut messages),
                &viewport,
            );
            hint.as_widget_mut()
                .overlay(tree, Layout::new(&node), &renderer, &viewport, Vector::ZERO)
                .is_some()
        };
        let drawn = || Event::Window(window::Event::RedrawRequested(std::time::Instant::now()));
        assert!(!open(&mut tree, drawn()));
        tree.children[0].state.downcast_mut::<Focus>().focus();
        assert!(open(&mut tree, drawn()));
        // Moving the hand somewhere else does not close it, and a click there does.
        let position = iced::Point::new(150.0, 150.0);
        assert!(open(
            &mut tree,
            Event::Mouse(mouse::Event::CursorMoved { position })
        ));
        let left = mouse::Button::Left;
        open(&mut tree, Event::Mouse(mouse::Event::ButtonPressed(left)));
        open(&mut tree, Event::Mouse(mouse::Event::ButtonReleased(left)));
        assert!(!open(&mut tree, drawn()));
        assert!(messages.is_empty());
    }
}
