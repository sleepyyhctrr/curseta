#![cfg_attr(windows, windows_subsystem = "windows")]

use cursor_core::system::PointerSystem;
#[cfg(not(windows))]
use cursor_ui::Why;
use cursor_ui::{App, Lang, Outfit, Reach, art, view};
use iced::Size;

/// The desktop, where changes are visible, and the optional theme installer.
type Desktop = (Box<dyn PointerSystem>, Reach, Option<(Outfit, String)>);

#[cfg(windows)]
fn desktop() -> cursor_core::Result<Desktop> {
    let windows = cursor_windows::WindowsPointers::of_this_user()?;
    Ok((Box::new(windows), Reach::Now, None))
}
#[cfg(target_os = "linux")]
fn desktop() -> cursor_core::Result<Desktop> {
    if std::env::var_os("XCURSOR_THEME").is_some_and(|theme| theme != "default") {
        return Ok(rehearsal(Why::Variable));
    }
    let Ok(linux) = cursor_linux::of_this_user() else {
        return Ok(rehearsal(Why::Desktop));
    };
    let reach = if !linux.takes_effect_now() {
        Reach::NextSession
    } else if std::env::var_os("WAYLAND_DISPLAY").is_none_or(|display| display.is_empty()) {
        Reach::Outside
    } else {
        Reach::Now
    };
    let wardrobe = linux.wardrobe();
    let theme_setting = wardrobe.theme_setting();
    let outfit: Outfit = Box::new(move |pack, install| wardrobe.dress(pack, install));
    Ok((Box::new(linux), reach, Some((outfit, theme_setting))))
}
#[cfg(not(any(windows, target_os = "linux")))]
fn desktop() -> cursor_core::Result<Desktop> {
    Ok(rehearsal(Why::Desktop))
}
/// On a desktop that cannot be changed, everything happens in memory.
#[cfg(not(windows))]
fn rehearsal(why: Why) -> Desktop {
    let memory = cursor_core::system::MemorySystem::default();
    (Box::new(memory), Reach::Never(why), None)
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
    let (system, reach, outfit) = desktop().map_err(|e| e.to_string())?;
    let app = App::new(
        &root,
        system,
        !matches!(reach, Reach::Never(_)),
        Lang::of_the_system(),
    )
    .map_err(|e| e.to_string())?
    .reaching(reach);
    let app = match outfit {
        Some((outfit, theme_setting)) => app.with_theme_setting(theme_setting).dressed_by(outfit),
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
