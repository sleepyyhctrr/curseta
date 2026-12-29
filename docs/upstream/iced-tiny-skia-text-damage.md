# Draft for Iced: stale text pixels after partial redraw at fractional DPI

Iced 0.14.0 with `iced_tiny_skia` 0.14.1 on Windows 11 at 150% scaling. The app uses the software renderer and Segoe UI. This draft is for local review.

When text in a retained window changes, parts of the old text can remain around its edges. A full-window repaint removes them immediately. In Punterola this was visible when navigating between views that change labels. A change to the theme background smaller than one 8-bit colour step forces a full repaint and avoids the artefact. The visible background stays the same.

## How to investigate

At 150%, open a Windows Iced app using the `tiny-skia` feature and a fixed theme. Put two texts of different lengths in the same position, preferably at a fractional physical origin, and switch between them with the keyboard. Include a text near a scrollable clip boundary. Inspect the result after a partial redraw and compare it pixel for pixel with a full repaint of the same view. A standalone reproducer still needs validation. Punterola currently masks the issue in normal use with the theme-background workaround.

## Code path

- `iced_tiny_skia/src/layer.rs` computes text damage from `Text::visible_bounds()` in `iced_graphics/src/text.rs`. For a paragraph this is the layout box intersected with its clip. The quad and image paths include padding in their damage rectangles.
- `iced_tiny_skia/src/text.rs` positions the rendered glyph using the rounded physical origin and the rasterizer's glyph placement offsets. Those pixel bounds can differ from the scaled logical layout box, especially at fractional DPI.
- `Renderer::draw` in `iced_tiny_skia/src/lib.rs` multiplies the damage bounds by the scale factor and clears the resulting rectangle with antialiasing disabled. It leaves the pixels outside that rectangle intact. If the glyph touches a pixel outside the rectangle, that pixel can survive after the text disappears.

The likely mismatch is between the logical damage box and the physical glyph bounds. A regression test could compare the partial redraw and full repaint on the same retained buffer. Two changes worth testing are rounding the physical damage bounds outwards and bounding text damage by glyph ink, including overhang. Rounding alone may miss glyphs that extend beyond the layout box.
