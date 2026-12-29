#![cfg_attr(windows, windows_subsystem = "windows")]

use cursor_core::system::PointerSystem;
use cursor_ui::{App, Lang, Outfit, art, view};
use iced::Size;

/// The pointers of this computer, whether they are real, and how a pack is worn when it is not as in Windows.
type Desktop = (Box<dyn PointerSystem>, bool, Option<(Outfit, bool)>);

#[cfg(windows)]
fn desktop() -> cursor_core::Result<Desktop> {
    let windows = cursor_windows::WindowsPointers::of_this_user()?;
    Ok((Box::new(windows), true, None))
}
#[cfg(target_os = "linux")]
fn desktop() -> cursor_core::Result<Desktop> {
    let Ok(linux) = cursor_linux::of_this_user() else {
        return Ok(rehearsal());
    };
    let (wardrobe, later) = (linux.wardrobe(), !linux.takes_effect_now());
    let outfit: Outfit = Box::new(move |pack, install| wardrobe.dress(pack, install));
    Ok((Box::new(linux), true, Some((outfit, later))))
}
#[cfg(not(any(windows, target_os = "linux")))]
fn desktop() -> cursor_core::Result<Desktop> {
    Ok(rehearsal())
}
/// On a desktop that cannot be changed, everything happens in memory.
#[cfg(not(windows))]
fn rehearsal() -> Desktop {
    let memory = cursor_core::system::MemorySystem::default();
    (Box::new(memory), false, None)
}

fn start() -> Result<App, String> {
    let home = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA")
    } else {
        std::env::var_os("XDG_DATA_HOME").or_else(|| {
            Some(
                std::path::Path::new(&std::env::var_os("HOME")?)
                    .join(".local/share")
                    .into(),
            )
        })
    };
    let home = home.ok_or("there is no folder for the data of this user")?;
    let root = cursor_core::library::home(std::path::Path::new(&home));
    let (system, real, outfit) = desktop().map_err(|e| e.to_string())?;
    let app = App::new(&root, system, real, Lang::of_the_system()).map_err(|e| e.to_string())?;
    let app = match outfit {
        Some((outfit, later)) => app.dressed_by(outfit, later),
        None => app,
    };
    let collection = std::env::current_exe()
        .map(|exe| cursor_core::collection::Collection::of_the_program(&exe))
        .unwrap_or_default();
    Ok(app.with_collection(collection))
}

fn main() -> std::process::ExitCode {
    let app = match start() {
        Ok(app) => std::cell::RefCell::new(Some(app)),
        Err(problem) => {
            rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("Punterola")
                .set_description(problem)
                .show();
            return 1.into();
        }
    };
    let boot = move || {
        app.take()
            .or_else(|| start().ok())
            .unwrap_or_else(|| std::process::exit(1))
    };
    let mut program = iced::application(boot, App::update, view)
        .title("Punterola")
        .theme(App::theme)
        .subscription(App::subscription)
        .default_font(art::text_font())
        .window(iced::window::Settings {
            size: Size::new(1240.0, 780.0),
            min_size: Some(Size::new(900.0, 600.0)),
            icon: art::window_icon(),
            ..Default::default()
        });
    for font in art::fonts() {
        program = program.font(font);
    }
    let run = program.run();
    match run {
        Ok(()) => 0.into(),
        Err(_) => 1.into(),
    }
}
