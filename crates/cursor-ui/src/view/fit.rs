//! One line of text that ends in an ellipsis when it does not fit, whatever the width that is left for it.

use iced::advanced::text::{self, Paragraph as _, Renderer as _};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Layout, Widget, layout, renderer};
use iced::{Color, Fill, Length, Pixels, Rectangle, Renderer, Shrink, Size, Theme, mouse};

use super::Piece;
use crate::Message;

type Paragraph = <Renderer as text::Renderer>::Paragraph;

pub(super) fn line<'a>(words: String, size: u32, colour: Color, font: iced::Font) -> Piece<'a> {
    iced::Element::new(Line {
        words,
        size: size.into(),
        colour,
        font,
    })
}

struct Line {
    words: String,
    size: Pixels,
    colour: Color,
    font: iced::Font,
}

impl Line {
    fn paragraph(&self, words: &str) -> Paragraph {
        Paragraph::with_text(text::Text {
            content: words,
            bounds: Size::INFINITE,
            size: self.size,
            line_height: text::LineHeight::default(),
            font: self.font,
            align_x: text::Alignment::Default,
            align_y: iced::alignment::Vertical::Top,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::None,
        })
    }

    /// The longest beginning that fits with its ellipsis.
    fn fitting(&self, width: f32) -> Paragraph {
        let whole = self.paragraph(&self.words);
        if whole.min_width() <= width {
            return whole;
        }
        let ends: Vec<usize> = self.words.char_indices().map(|(at, _)| at).collect();
        let cut = |count: usize| {
            let end = ends.get(count).copied().unwrap_or(self.words.len());
            self.paragraph(&format!("{}…", self.words[..end].trim_end()))
        };
        let (mut fits, mut over) = (0, ends.len());
        while fits + 1 < over {
            let middle = (fits + over) / 2;
            if cut(middle).min_width() <= width {
                fits = middle;
            } else {
                over = middle;
            }
        }
        cut(fits)
    }
}

impl Widget<Message, Theme, Renderer> for Line {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Paragraph>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Paragraph::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Fill, Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        let width = limits.max().width;
        let paragraph = self.fitting(width);
        let size = Size::new(width, paragraph.min_height());
        *tree.state.downcast_mut::<Paragraph>() = paragraph;
        layout::Node::new(size)
    }

    /// Whoever reads the window without seeing it gets the whole name.
    fn operate(
        &mut self,
        _: &mut Tree,
        layout: Layout<'_>,
        _: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.text(None, layout.bounds(), &self.words);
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
        renderer.fill_paragraph(
            tree.state.downcast_ref::<Paragraph>(),
            layout.bounds().position(),
            self.colour,
            *viewport,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_cut_only_when_it_does_not_fit() {
        let line = |words: &str| Line {
            words: words.into(),
            size: Pixels(13.0),
            colour: Color::BLACK,
            font: crate::art::text_font(),
        };
        let short = line("Brisa");
        let whole = short.paragraph("Brisa").min_width();
        assert_eq!(short.fitting(200.0).min_width(), whole);
        for name in ["W".repeat(300), "ñandú 指针 ".repeat(40)] {
            let width = line(&name).fitting(200.0).min_width();
            assert!(width <= 200.0 && width > 170.0, "{name}: {width}");
        }
        // Not even the ellipsis fits, and nothing breaks.
        line("Brisa").fitting(0.0);
    }
}
