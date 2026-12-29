# Draft for Iced: a small animation repaints and presents the whole window

`vendor/iced_tiny_skia` is `iced_tiny_skia` 0.14.1 from crates.io with two changes, all of them marked with `PUNTEROLA`. The workspace uses it through `[patch.crates-io]`.

1. **Present only what changed (Windows).** The compositor knows the damaged rectangles, but it calls Softbuffer's `present`, which copies the whole window. It now calls `present_with_damage` with those rectangles rounded outwards to whole pixels. Everything is still presented when `GetUpdateRect` says, just before presenting, that Windows has lost a part of the window, when nothing changed, and when any quad has a shadow, because Iced draws the shadows outside of the damaged region.
2. **Fill only the damaged region.** To repaint a small region, `draw_quad` filled every quad under it whole, through a mask. When the region is inside a quad, away from its border and corners, and the quad has a plain colour and no shadow, only the region is filled. The original code is in `draw_whole_quad`.

On other systems the first one does not apply: X11 does not always keep what a window had, and Wayland changes between buffers of different ages. They would need their own tests.

## A limit

When Windows asks for a repaint while the program is busy with another event, winit lets the default procedure mark the window as painted and asks for a redraw later. By then `GetUpdateRect` tells nothing. If nothing changed, everything is presented and the window is right. If an animation changed in that same redraw, only the animation is presented, and what was lost waits for the next whole one, which comes with any message that is not only a movement of the mouse. It was not seen when minimizing, restoring, resizing and calling `InvalidateRect`.

## Checks

`cargo test -p iced_tiny_skia`, which CI runs apart because the copy is outside of the workspace, covers with the same numbers in every run:

- `draw_quad` against the original code, byte by byte, in 2400 regions with three quads each, at eight scales from 25 to 200%, with borders, round corners, transparency and positions between pixels. More than 1000 quads take the short way.
- that the interior of a quad has a single colour, and that a small quad has none.
- that the presented rectangles cover every pixel that they touch and stay inside of the window.

It does not cover gradients, shadows, text and images, which keep their original code, nor what Windows shows. Before the short way was moved to its own function, 2800 whole scenes with text and images were also compared once with the crate from crates.io. Pictures of the real application were compared with those of the previous version. Neither comparison is in the repository.

The full repaint of `App::theme` against the remains of old words stays as it was.

## Keeping it

When Iced is updated, compare `vendor/iced_tiny_skia` with the crate of the same version (`grep -rn PUNTEROLA vendor`) and carry over the changes, or remove the folder and the `[patch.crates-io]` section. Without them everything works the same, only slower.
