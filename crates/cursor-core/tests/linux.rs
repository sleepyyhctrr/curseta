//! What Punterola writes for Linux, read back.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use cursor_core::library::Library;
use cursor_core::linux_theme::{Theme, names};
use cursor_core::{Frame, Image, Pack, PackInfo, Pointer, Role, Step, limits, xcursor};

fn image(side: u32, colour: [u8; 4]) -> Image {
    let pixels = colour.repeat((side * side) as usize);
    Image::new(side, side, (side / 8, side / 4), pixels).unwrap()
}

fn frame(colour: [u8; 4]) -> Frame {
    Frame::new([24, 32, 64].map(|s| image(s, colour)).to_vec()).unwrap()
}

fn moving() -> Pointer {
    let step = |frame, jiffies| Step { frame, jiffies };
    Pointer::animated(
        vec![frame([255, 0, 0, 255]), frame([0, 0, 255, 255])],
        vec![step(0, 1), step(1, 2), step(0, 7), step(1, 3600)],
    )
    .unwrap()
}

#[test]
fn an_xcursor_goes_and_comes_back() {
    let still = Pointer::still(frame([10, 20, 30, 255]));
    let back = xcursor::read(&xcursor::write(&still).unwrap()).unwrap();
    assert_eq!(back, still);

    let back = xcursor::read(&xcursor::write(&moving()).unwrap()).unwrap();
    let times: Vec<u32> = back.steps().iter().map(|s| s.jiffies).collect();
    assert_eq!(times, [1, 2, 7, 3600]);
    for (read, written) in back.steps().iter().zip(moving().steps()) {
        assert_eq!(back.frames()[read.frame], moving().frames()[written.frame]);
    }
}

#[test]
fn colours_are_premultiplied() {
    let half = Pointer::still(Frame::new(vec![image(8, [200, 100, 0, 128])]).unwrap());
    let data = xcursor::write(&half).unwrap();
    // Header, one entry of the list and the header of the image: the first pixel, as blue, green, red and alpha.
    assert_eq!(data[16 + 12 + 36..][..4], [0, 50, 100, 128]);
    let back = xcursor::read(&data).unwrap();
    let pixel = &back.frames()[0].images()[0].pixels()[..4];
    for (read, written) in pixel.iter().zip([200u8, 100, 0, 128]) {
        assert!(read.abs_diff(written) <= 1, "{pixel:?}");
    }
}

#[test]
fn a_size_that_a_frame_lacks_is_borrowed() {
    let step = |frame| Step { frame, jiffies: 3 };
    let small = Frame::new(vec![image(32, [1, 1, 1, 255])]).unwrap();
    let pointer =
        Pointer::animated(vec![frame([2, 2, 2, 255]), small], vec![step(0), step(1)]).unwrap();
    let back = xcursor::read(&xcursor::write(&pointer).unwrap()).unwrap();
    assert_eq!(back.steps().len(), 2);
    assert_eq!(back.frames()[1].images().len(), 3);
}

#[test]
fn an_animation_too_long_to_read_is_not_written() {
    let steps = (0..limits::FRAMES + 2)
        .map(|i| Step {
            frame: i % 2,
            jiffies: 1,
        })
        .collect();
    let frames = vec![frame([1, 1, 1, 255]), frame([2, 2, 2, 255])];
    assert!(xcursor::write(&Pointer::animated(frames, steps).unwrap()).is_err());
}

#[test]
fn a_theme_of_linux() {
    let temp = tempfile::tempdir().unwrap();
    let pack = Pack {
        info: PackInfo {
            name: "Peña azul\nInherits=evil".into(),
            author: Some("José Núñez".into()),
            license: Some("CC-BY-SA-4.0".into()),
            ..PackInfo::default()
        },
        pointers: BTreeMap::from([
            (Role::Arrow, Pointer::still(frame([1, 2, 3, 255]))),
            (Role::Wait, moving()),
            (Role::Pin, Pointer::still(frame([4, 5, 6, 255]))),
        ]),
        license_text: Some("Share alike.".into()),
        ..Pack::default()
    };
    let library = Library::open(temp.path().join("packs")).unwrap();
    let theme = Theme::of(&library.add(&pack).unwrap(), Some("Adwaita")).unwrap();
    let folder = temp.path().join("mis iconos/punterola-peña");
    theme.write_new(&folder).unwrap();

    let index = std::fs::read_to_string(folder.join("index.theme")).unwrap();
    assert_eq!(
        index,
        "[Icon Theme]\nName=Peña azul Inherits=evil\n\
         Comment=Author: José Núñez. License: CC-BY-SA-4.0.\nInherits=Adwaita\n"
    );
    let read = |name: &str| std::fs::read(folder.join("cursors").join(name)).unwrap();
    for name in ["default", "left_ptr", "arrow"] {
        assert_eq!(read(name), read("default"));
    }
    assert!(xcursor::read(&read("watch")).unwrap().is_animated());
    // What the pack does not bring is not there, so that it is inherited.
    assert!(!folder.join("cursors/pointer").exists());
    assert_eq!(
        std::fs::read(folder.join("LICENSE.txt")).unwrap(),
        b"Share alike."
    );
    #[cfg(unix)]
    assert_eq!(
        std::fs::read_link(folder.join("cursors/left_ptr")).unwrap(),
        std::path::Path::new("default")
    );

    // A second time, or over something of somebody else, nothing is touched.
    std::fs::write(folder.join("index.theme"), "mine").unwrap();
    assert!(theme.write_new(&folder).is_err());
    assert_eq!(std::fs::read(folder.join("index.theme")).unwrap(), b"mine");
}

#[test]
fn every_name_is_given_once_and_the_guesses_agree() {
    let all: Vec<&str> = Role::ALL.into_iter().flat_map(names).copied().collect();
    let once: std::collections::BTreeSet<&str> = all.iter().copied().collect();
    assert_eq!(once.len(), all.len());
    for role in Role::ALL {
        if let Some(own) = names(role).first() {
            assert_eq!(Role::guess(own, true).map(|(r, _)| r), Some(role), "{own}");
        }
    }
}
