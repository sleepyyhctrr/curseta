#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use cursor_core::{Error, Frame, Image, Pointer, Step, ani, cur, limits, read, read_first, write};

fn image(side: u32, hotspot: (u32, u32), seed: u8) -> Image {
    let pixels = (0..side * side)
        .flat_map(|i| {
            if i % 5 == 0 {
                [0, 0, 0, 0]
            } else {
                [i as u8, seed, (i >> 3) as u8, 255 - (i % 3) as u8 * 60]
            }
        })
        .collect();
    Image::new(side, side, hotspot, pixels).unwrap()
}

#[test]
fn cur_keeps_every_size_pixel_and_hotspot() {
    let pointer = Pointer::still(
        Frame::new(vec![
            image(32, (4, 2), 1),
            image(48, (6, 3), 2),
            image(256, (255, 0), 3),
        ])
        .unwrap(),
    );
    let bytes = write(&pointer).unwrap();
    assert_eq!(bytes[..6], [0, 0, 2, 0, 3, 0], "type 2 and three images");
    assert_eq!(
        bytes[6..14],
        [32, 32, 0, 0, 4, 0, 2, 0],
        "the hotspot is where an icon keeps planes and bits"
    );
    assert_eq!(bytes[38], 0, "256 is written as zero");
    assert_eq!(read(&bytes).unwrap(), pointer);
}

#[test]
fn ani_that_counts_its_header_in_its_size_opens() {
    let frames = (0..2)
        .map(|i| Frame::new(vec![image(32, (1, 1), i)]).unwrap())
        .collect();
    let step = |frame| Step { frame, jiffies: 6 };
    let pointer = Pointer::animated(frames, vec![step(0), step(1)]).unwrap();
    let mut bytes = write(&pointer).unwrap();
    // As the tool of some Linux packs writes it for Windows: eight bytes more than there are.
    let all = bytes.len() as u32;
    bytes[4..8].copy_from_slice(&all.to_le_bytes());
    assert_eq!(read(&bytes).unwrap(), pointer);
    // A file that was cut is still refused.
    assert!(read(&bytes[..bytes.len() - 100]).is_err());
}

#[test]
fn ani_keeps_frames_order_and_durations() {
    let frames = (0..3)
        .map(|n| Frame::new(vec![image(32, (1, 1), n)]).unwrap())
        .collect();
    let steps = [(0, 5), (2, 9), (1, 5), (2, 1)]
        .map(|(frame, jiffies)| Step { frame, jiffies })
        .to_vec();
    let pointer = Pointer::animated(frames, steps).unwrap();
    let bytes = write(&pointer).unwrap();
    assert_eq!((&bytes[..4], &bytes[8..12]), (&b"RIFF"[..], &b"ACON"[..]));
    assert_eq!(read(&bytes).unwrap(), pointer);
    // 5 jiffies are 83 ms. After 20 it goes round.
    assert_eq!(pointer.at(100), Some(&pointer.frames()[2]));
    assert_eq!(pointer.at(334), Some(&pointer.frames()[0]));
    assert!(matches!(cur::write(&pointer), Err(Error::Invalid(_))));
}

#[test]
fn a_hotspot_out_of_the_image_is_refused() {
    assert!(matches!(
        Image::new(32, 32, (32, 0), vec![0; 4096]),
        Err(Error::Hotspot { x: 32, .. })
    ));
    let mut bytes = write(&Pointer::still(
        Frame::new(vec![image(32, (0, 0), 0)]).unwrap(),
    ))
    .unwrap();
    bytes[10] = 40;
    assert!(matches!(
        read(&bytes),
        Err(Error::Hotspot {
            x: 40,
            y: 0,
            width: 32,
            height: 32
        })
    ));
}

#[test]
fn broken_files_are_errors_and_never_a_crash() {
    let still = write(&Pointer::still(
        Frame::new(vec![image(16, (3, 3), 9)]).unwrap(),
    ))
    .unwrap();
    let frames: Vec<_> = (0..2)
        .map(|n| Frame::new(vec![image(16, (0, 0), n)]).unwrap())
        .collect();
    let moving = ani::write(
        &Pointer::animated(
            frames,
            vec![
                Step {
                    frame: 0,
                    jiffies: 2,
                },
                Step {
                    frame: 1,
                    jiffies: 2,
                },
            ],
        )
        .unwrap(),
    )
    .unwrap();
    for good in [still, moving, xcursor(&[(24, 2)])] {
        for cut in 0..good.len() {
            assert!(read(&good[..cut]).is_err(), "cut at {cut}");
        }
        // Any byte with any extreme value: it may still be a pointer, but it must answer.
        for at in 0..good.len().min(400) {
            for value in [0, 1, 0x7F, 0x80, 0xFF] {
                let mut bad = good.clone();
                bad[at] = value;
                let _ = read(&bad);
            }
        }
    }
    assert!(matches!(
        read(&vec![0; limits::FILE + 1]),
        Err(Error::TooLarge(_))
    ));
}

/// Sizes with their number of frames, half transparent red.
fn xcursor(sizes: &[(u32, u32)]) -> Vec<u8> {
    let images: Vec<(u32, u32)> = sizes
        .iter()
        .flat_map(|(side, frames)| (0..*frames).map(move |f| (*side, f)))
        .collect();
    let mut toc = Vec::new();
    let mut body = Vec::new();
    let start = 16 + 12 * images.len() as u32;
    for (side, frame) in &images {
        for v in [0xfffd_0002, *side, start + body.len() as u32] {
            toc.extend_from_slice(&u32::to_le_bytes(v));
        }
        for v in [
            36,
            0xfffd_0002,
            *side,
            1,
            *side,
            *side,
            2,
            3,
            50 * (frame + 1),
        ] {
            body.extend_from_slice(&u32::to_le_bytes(v));
        }
        for _ in 0..side * side {
            body.extend_from_slice(&[0, 0, 128, 128]);
        }
    }
    let mut out = b"Xcur".to_vec();
    for v in [16, 0x1_0000, images.len() as u32] {
        out.extend_from_slice(&u32::to_le_bytes(v));
    }
    out.extend(toc);
    out.extend(body);
    out
}

#[test]
fn xcursor_becomes_a_windows_pointer() {
    let pointer = read(&xcursor(&[(24, 3), (32, 3), (48, 1)])).unwrap();
    assert_eq!(pointer.frames().len(), 3);
    assert_eq!(
        pointer.frames()[0].images().len(),
        2,
        "a size without all the frames is left out"
    );
    assert_eq!(
        pointer
            .steps()
            .iter()
            .map(|s| s.jiffies)
            .collect::<Vec<_>>(),
        [3, 6, 9]
    );
    let first = &pointer.frames()[0].images()[0];
    assert_eq!(
        (first.hotspot(), &first.pixels()[..4]),
        ((2, 3), &[255, 0, 0, 128][..])
    );
    assert_eq!(read(&write(&pointer).unwrap()).unwrap(), pointer);
}

/// The pointers that come with Windows are the best sample of odd files. Set `PUNTEROLA_CURSORS` to a folder to use them.
#[test]
fn real_pointers_can_be_read_and_written() {
    let Some(folder) = std::env::var_os("PUNTEROLA_CURSORS") else {
        return;
    };
    let (mut good, mut bad) = (0, Vec::new());
    for path in std::fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().path())
    {
        if !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("cur") || e.eq_ignore_ascii_case("ani"))
        {
            continue;
        }
        match read(&std::fs::read(&path).unwrap()) {
            Ok(pointer) => {
                assert_eq!(
                    read(&write(&pointer).unwrap()).unwrap().steps(),
                    pointer.steps()
                );
                good += 1;
            }
            Err(e) => bad.push(format!("{}: {e}", path.display())),
        }
    }
    println!("{good} read");
    assert!(
        bad.is_empty(),
        "{good} good, {} bad:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// As in the animations of Bibata: the same drawing of 32 under two smaller sizes, with the hotspot measured in each of them.
#[test]
fn a_png_that_is_larger_than_declared_keeps_its_aim() {
    let body = cur::png_bytes(&image(32, (0, 0), 7)).unwrap();
    let mut file = vec![0, 0, 2, 0, 2, 0];
    for (i, (side, x, y)) in [(16u8, 12u8, 1u8), (24, 18, 2)].into_iter().enumerate() {
        file.extend_from_slice(&[side, side, 0, 0, x, 0, y, 0]);
        file.extend_from_slice(&(body.len() as u32).to_le_bytes());
        file.extend_from_slice(&((38 + i * body.len()) as u32).to_le_bytes());
    }
    file.extend(body.repeat(2));
    let pointer = read(&file).unwrap();
    let images = pointer.frames()[0].images();
    assert_eq!(
        images
            .iter()
            .map(|i| (i.width(), i.hotspot()))
            .collect::<Vec<_>>(),
        [(32, (24, 2))]
    );
}

#[test]
fn the_first_moment_is_checked_as_much_as_the_whole() {
    let frames: Vec<Frame> = (0..4)
        .map(|n| Frame::new(vec![image(16, (1, 1), n), image(32, (2, 2), n)]).unwrap())
        .collect();
    let step = |frame| Step { frame, jiffies: 3 };
    let still = Pointer::still(frames[0].clone());
    let moving = Pointer::animated(frames.clone(), vec![step(2), step(0), step(3)]).unwrap();
    assert_eq!(read_first(&write(&still).unwrap()).unwrap(), still);

    let good = write(&moving).unwrap();
    assert_eq!(read_first(&good).unwrap(), still);
    let same = |bytes: &[u8]| match (read(bytes), read_first(bytes)) {
        (Ok(whole), Ok(first)) => assert_eq!(first.frames()[..], whole.frames()[..1]),
        (Err(whole), Err(first)) => assert_eq!(first.to_string(), whole.to_string()),
        (whole, first) => panic!("{whole:?} and {first:?}"),
    };
    for end in (0..good.len()).step_by(37) {
        same(&good[..end]);
    }
    for at in (0..good.len()).step_by(7).chain(0..220) {
        for value in [0, 1, 255] {
            let mut bad = good.clone();
            bad[at] = value;
            same(&bad);
        }
    }
}
