#![cfg_attr(windows, windows_subsystem = "windows")]

use cursor_core::system::PointerSystem;
use cursor_ui::{App, Lang, art, view};
use iced::Size;

#[cfg(windows)]
fn desktop() -> cursor_core::Result<(Box<dyn PointerSystem>, bool)> {
    Ok((
        Box::new(cursor_windows::WindowsPointers::of_this_user()?),
        true,
    ))
}
/// Until there is an adapter for the other systems, everything is a rehearsal in memory.
#[cfg(not(windows))]
fn desktop() -> cursor_core::Result<(Box<dyn PointerSystem>, bool)> {
    Ok((
        Box::new(cursor_core::system::MemorySystem::default()),
        false,
    ))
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
    let root =
        std::path::PathBuf::from(home.ok_or("there is no folder for the data of this user")?)
            .join("Curseta");
    let (system, real) = desktop().map_err(|e| e.to_string())?;
    App::new(&root, system, real, Lang::of_the_system()).map_err(|e| e.to_string())
}

fn main() -> std::process::ExitCode {
    let app = match start() {
        Ok(app) => std::cell::RefCell::new(Some(app)),
        Err(problem) => {
            rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("Curseta")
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
        .title("Curseta")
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
