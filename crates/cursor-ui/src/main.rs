#![cfg_attr(windows, windows_subsystem = "windows")]

use cursor_core::system::PointerSystem;
#[cfg(not(windows))]
use cursor_ui::Why;
use cursor_ui::{App, Gallery, Lang, Outfit, Reach, art, view};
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
    Ok(match cursor_linux::Surroundings::of_this_process() {
        Ok(around) => desktop_of(around),
        Err(_) => rehearsal(Why::Desktop),
    })
}
#[cfg(target_os = "linux")]
fn desktop_of(mut around: cursor_linux::Surroundings) -> Desktop {
    // With the theme fixed by the session no pack can be used, but what was changed before can still be taken back.
    let variable = around
        .xcursor_theme
        .take()
        .is_some_and(|theme| !theme.is_empty() && theme != "default");
    let refusal = if variable {
        Why::Variable
    } else {
        Why::Desktop
    };
    let Ok(linux) = cursor_linux::LinuxPointers::new(around) else {
        return rehearsal(refusal);
    };
    let reach = if variable {
        Reach::Never(Why::Variable)
    } else if !linux.takes_effect_now() {
        Reach::NextSession
    } else if std::env::var_os("WAYLAND_DISPLAY").is_none_or(|display| display.is_empty()) {
        Reach::Outside
    } else {
        Reach::Now
    };
    let wardrobe = linux.wardrobe();
    let theme_setting = wardrobe.theme_setting();
    let outfit: Outfit = Box::new(move |pack, install| wardrobe.dress(pack, install));
    (Box::new(linux), reach, Some((outfit, theme_setting)))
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
    // Before anything else: its pictures are read while the rest opens.
    let gallery: Gallery = std::env::current_exe()
        .map(|exe| cursor_core::collection::Collection::of_the_program(&exe))
        .unwrap_or_default()
        .into();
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
    let real = outfit.is_some() || !matches!(reach, Reach::Never(_));
    let app = App::new(&root, system, real, Lang::of_the_system())
        .map_err(|e| e.to_string())?
        .reaching(reach);
    let app = match outfit {
        Some((outfit, theme_setting)) => app.with_theme_setting(theme_setting).dressed_by(outfit),
        None => app,
    };
    Ok(app.with_collection(gallery))
}

fn main() -> std::process::ExitCode {
    // Looking at every font of the computer takes a while, and it can be done while the packs are read.
    std::thread::spawn(|| {
        iced::advanced::graphics::text::font_system();
    });
    let (app, initial_lang) = match start() {
        Ok(app) => {
            let lang = app.lang();
            (std::cell::RefCell::new(Some(app)), lang)
        }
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
        let mut app = app
            .take()
            .or_else(|| start().ok())
            .unwrap_or_else(|| std::process::exit(1));
        let begun = app.begin();
        (app, begun)
    };
    let mut program = iced::application(boot, App::update, view)
        .title("Punterola")
        .theme(App::theme)
        .subscription(App::subscription)
        .default_font(art::text_font_for(initial_lang))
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

#[cfg(all(test, target_os = "linux"))]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_theme_fixed_by_the_session_keeps_the_real_desktop_for_going_back() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join(".icons/default");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(
            folder.join("index.theme"),
            "[Icon Theme]\nInherits=before\n",
        )
        .unwrap();
        let reach = |theme: &str| {
            let (system, reach, outfit) = desktop_of(cursor_linux::Surroundings {
                home: home.path().into(),
                config_home: None,
                data_home: None,
                xcursor_path: Some("~/.icons".into()),
                xcursor_theme: Some(theme.into()),
                desktop: String::new(),
                kde_version: None,
                graphical: true,
                path: Default::default(),
                system_icons: Vec::new(),
                patience: std::time::Duration::from_secs(1),
            });
            let (_, setting) = outfit.unwrap();
            let now = system.read(&[setting.as_str()]).unwrap();
            assert!(format!("{now:?}").contains("Inherits=before"), "{now:?}");
            reach
        };
        assert_eq!(reach("Adwaita"), Reach::Never(Why::Variable));
        assert_eq!(reach(""), Reach::NextSession);
        assert_eq!(reach("default"), Reach::NextSession);
    }
}
