# Interface verification

## CPU at 150% scaling

Windows 11 x64, Windows GNU release builds, tiny-skia, 1240 × 780 logical pixels. Both builds used the 17 original pointers from `presets/concept.json`, with the Busy cursor selected at size 48 and animated in the inspector. Each sample is three seconds of process CPU time divided by measured wall time, on the scale of one logical core. The test used copies of the same temporary local profile. Samples below are from runs in which the test window was foreground at the readings.

| Build or probe | Library idle | Pack idle | Busy, three samples |
| --- | ---: | ---: | --- |
| Starting commit `1234a9e` | 0.00% | 0.00% | 6.74%, 10.40%, 6.22% |
| Inherited widget clock | 0.00% | 0.00% | 6.23%, 5.19%, 6.74% |
| Final build | 0.00% | 0.00% | 7.80%, 8.85%, 5.72% |
| Widget clock with the image held still | 0.00% | 0.00% | 1.04%, 2.60%, 2.60% |

The final build did not reach 5% or show a reproducible drop relative to the starting commit. The widget clock avoids rebuilding the view on every frame, and the final captures showed distinct frames at the original size. The test did not quantify perceived smoothness or the timing of individual frames.

The fixed-image probe still requested the animation's redraws, so it measured the cost of the wakeups plus an unchanged draw and present. The additional cost of animation is consistent with raster work. Iced clears the clip mask for intersecting layers and calls Softbuffer's full-buffer `present` even though it repaints only the damaged rectangle. These are source observations, with no per-function timing. Keeping short animations in the raster cache was tested locally and gave no stable improvement. That experiment was discarded.

## Partial presents and start

Windows 11 x64 at 150%, Windows GNU release builds, 29 December 2026, with the 39 included packs. Commit `c5626f5` against the same one with this change, taking turns in the same run. Medians, with the lowest and the highest sample. CPU is counted in process cycles, on the scale of one logical core.

| | Before | After |
| --- | --- | --- |
| Whole gallery, empty library | 190 ms (178-237) | 147 ms (134-166) |
| Whole gallery, 10 packs in the library | 271 ms (258-294) | 161 ms (148-174) |
| Whole gallery, 10 packs without `included.json` | 290 ms (262-309) | 167 ms (144-199) |
| Hand moving over a sample | 36.3% (35.4-37.8) | 12.9% (12.5-13.3) |
| Animated cursor in the inspector | 6.02% (5.45-6.36) | 2.15% (1.99-2.34) |
| Idle | 0.00% | 0.00% |
| Use, until it is applied to a system in memory | 125-133 ms (64-239) | 112-122 ms (73-198) |
| Eye, until the pack opens | 45-52 ms (9-137) | 40-42 ms (8-98) |
| Working set, gallery with 10 packs | 60.1 MB | 49.3 MB |
| Working set, pack open and animated | 52.2 MB | 43.2 MB |
| Working set, gallery with an empty library | 39.5 MB | 39.7 MB |

The time of the gallery ends when the samples of the first row are complete. The window went straight to the whole gallery, without a picture with empty samples. The room for them is there in case they come late. Using a pack mostly waits for its files to be safe on the disk, which has not changed, so its difference is within the noise.

Of the 4 to 5 ms that a frame of an animation took, about half was Iced presenting the whole window and the other half was filling again the whole panels under the picture. See [the changes to iced_tiny_skia](upstream/iced-tiny-skia-partial-present.md). The start waited for the fonts of the system, for 24 frames of a drawing that only shows one, for every frame of every pointer of the chosen pack, for the pictures of the gallery, and for reading the files one by one.

A faster path to read 32-bit bitmaps gave no difference that could be told from the noise and was discarded. A simulated mouse over the window cost the same in both.

## Tests and screenshots

- `dev.sh interfaz linux`: Clippy and 64 tests passed.
- `dev.sh interfaz win`: Clippy and 53 tests passed. The unadjusted WSL harness gives the Windows CLI tests Unix paths to their executable and preset. A local Rust compiler wrapper supplies Windows-accessible paths for those tests. The test and product code stayed the same.
- `dev.sh interfaz shots`: Clippy and 19 tests passed. Reviewed 54 screenshots including both languages, light and dark themes, and two window sizes. Screenshots use only original artwork. The external-pack check renders in memory.
- The real Windows app showed the Tab and Shift+Tab focus order, search focus, and automatic scrolling to focused cards in Spanish on Alabaster and in English on Carbon. Enter and Space opened the catalogue, and Space activated its Windows filter. The test only used an isolated library.
- The licence generator ran with the locked dependencies from the local Cargo cache and produced a byte-identical file. The settings action was checked in the UI snapshots. The system clipboard was left alone in the live test.
- The text-damage workaround remains active. The upstream draft identifies the likely damage-bounds mismatch. A standalone reproducer without the workaround has yet to be verified.
