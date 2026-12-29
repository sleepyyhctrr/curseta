//! Every desktop with programs that are not real, in a home of its own. Nothing of the computer is touched.
#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use cursor_core::history::History;
use cursor_core::library::{Installed, Library};
use cursor_core::system::{PointerSystem, State, Value};
use cursor_core::{Error, Frame, Image, Pack, PackInfo, Pointer, Role};
use cursor_linux::{Desktop, LinuxPointers, Surroundings};

/// A program that was just written cannot be run while another test is starting one, so they take turns.
static TURN: Mutex<()> = Mutex::new(());

/// Keeps what is set in `$HOME/fake`. `broken` makes the next `set` or `reset` write and then fail.
const GSETTINGS: &str = r#"
kept="$HOME/fake/$2"
[ "$3" != cursor-size ] || kept="$kept-size"
case "$1" in
writable) echo true;;
get) if [ "$GSETTINGS_BACKEND" != memory ] && [ -f "$kept" ]; then cat "$kept"; else echo "'Adwaita'"; fi;;
set) printf '%s\n' "$4" > "$kept";;
reset) rm -f "$kept";;
esac
if [ "$1" = set ] || [ "$1" = reset ]; then
  if [ -f "$HOME/fake/broken" ]; then rm "$HOME/fake/broken"; exit 1; fi
fi
"#;
const DCONF: &str = r#"
case "$2" in
-d) [ ! -f "$HOME/fake/managed-size" ] || cat "$HOME/fake/managed-size";;
/org/gnome/desktop/interface/cursor-size) file=org.gnome.desktop.interface-size;;
/org/cinnamon/desktop/interface/cursor-size) file=org.cinnamon.desktop.interface-size;;
/org/mate/desktop/peripherals/mouse/cursor-size) file=org.mate.peripherals-mouse-size;;
*) file=org.gnome.desktop.interface;;
esac
[ -n "$file" ] && [ -f "$HOME/fake/$file" ] && cat "$HOME/fake/$file"
exit 0
"#;
/// The only value of `kcminputrc` that matters, in a file of its own.
const KREADCONFIG: &str = r#"
[ "$XDG_CONFIG_DIRS" = /nonexistent ] || exit 3
file="$XDG_CONFIG_HOME/kcminputrc"
[ "$6" != cursorSize ] || file="$file-size"
if [ -f "$file" ]; then cat "$file"; else echo "$8"; fi
"#;
const KWRITECONFIG: &str = r#"
file="$XDG_CONFIG_HOME/kcminputrc"
[ "$6" != cursorSize ] || file="$file-size"
if [ "$7" = --delete ]; then rm -f "$file"; else printf '%s\n' "$8" > "$file"; fi
if [ -f "$HOME/fake/broken" ]; then rm "$HOME/fake/broken"; exit 1; fi
"#;
const XFCONF: &str = r#"
[ "$1 $2" = "--channel xsettings" ] || exit 3
file="$HOME/fake/xfce-theme"
sys="$HOME/fake/xfce-system-theme"
if [ "$4" = /Gtk/CursorThemeSize ]; then
  file="$HOME/fake/xfce-size"
  sys="$HOME/fake/xfce-system-size"
fi
if [ "$3" = --list ]; then
  [ ! -f "$HOME/fake/disconnected" ] || exit 1
  if [ "$XDG_CONFIG_HOME" = "$HOME/.config" ]; then
    if [ -f "$HOME/fake/xfce-theme" ] || [ -f "$HOME/fake/xfce-system-theme" ]; then echo /Gtk/CursorThemeName; fi
    if [ -f "$HOME/fake/xfce-size" ] || [ -f "$HOME/fake/xfce-system-size" ]; then echo /Gtk/CursorThemeSize; fi
  else
    echo list >> "$HOME/fake/system-queries"
    if [ -f "$HOME/fake/xfce-system-theme" ]; then echo /Gtk/CursorThemeName; fi
    if [ -f "$HOME/fake/xfce-system-size" ]; then echo /Gtk/CursorThemeSize; fi
  fi
  exit 0
fi
case "$3 $4" in
  "--property /Gtk/CursorThemeName") kind=string;;
  "--property /Gtk/CursorThemeSize") kind=int;;
  *) exit 3;;
esac
if [ "$XDG_CONFIG_HOME" != "$HOME/.config" ]; then
  [ -z "$5" ] && cat "$sys"
  exit $?
fi
case "$5" in
'') if [ -f "$file" ]; then cat "$file"; else cat "$sys"; fi; exit $?;;
--reset) rm -f "$file";;
--set=*) [ -f "$file" ] || [ -f "$sys" ] || exit 5; printf '%s\n' "${5#--set=}" > "$file";;
--create)
  [ ! -f "$file" ] && [ ! -f "$sys" ] && [ "$6 $7" = "--type $kind" ] || exit 5
  printf '%s\n' "${8#--set=}" > "$file";;
*) exit 3;;
esac
if [ -f "$HOME/fake/broken" ]; then rm "$HOME/fake/broken"; exit 1; fi
"#;

const PRIVATE_BUS: &str = r#"
[ "$1" = -- ] || exit 3
shift
exec "$@"
"#;

const XFCE_DBUS: &str = r#"
case "$8" in
  org.xfce.Xfconf.IsPropertyLocked)
    if [ -f "$HOME/fake/locked-size" ]; then echo '(true,)'; else echo '(false,)'; fi;;
  org.xfce.Xfconf.GetProperty)
    if [ -f "$HOME/fake/xfce-size" ]; then val=$(cat "$HOME/fake/xfce-size"); else val=$(cat "$HOME/fake/xfce-system-size"); fi
    printf '(<%s>,)\n' "$val";;
  *) exit 3;;
esac
"#;

const DBUS_SEND: &str = r#"
echo "$4 $5" >> "$HOME/fake/signals"
"#;

struct Computer {
    temp: tempfile::TempDir,
    _turn: MutexGuard<'static, ()>,
}

impl Computer {
    fn with(programs: &[(&str, &str)]) -> Self {
        let turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        let computer = Self {
            temp: tempfile::tempdir().unwrap(),
            _turn: turn,
        };
        for folder in ["fake", ".config"] {
            fs::create_dir_all(computer.home().join(folder)).unwrap();
        }
        for theme in [
            "Adwaita",
            "Mi tema de Ñandú's",
            "Tema con espacios y tíldes",
            "other",
        ] {
            let cursors = computer.path("system").join(theme).join("cursors");
            fs::create_dir_all(&cursors).unwrap();
            fs::write(cursors.join("default"), b"private fixture").unwrap();
        }
        fs::create_dir_all(computer.path("bin")).unwrap();
        for (name, body) in programs {
            computer.program(name, body);
        }
        computer
    }

    fn gnome() -> Self {
        Self::with(&[("gsettings", GSETTINGS), ("dconf", DCONF)])
    }

    fn kde() -> Self {
        Self::with(&[
            ("kreadconfig6", KREADCONFIG),
            ("kwriteconfig6", KWRITECONFIG),
            ("dbus-send", DBUS_SEND),
        ])
    }

    fn xfce() -> Self {
        Self::with(&[
            ("xfconf-query", XFCONF),
            ("dbus-run-session", PRIVATE_BUS),
            ("gdbus", XFCE_DBUS),
        ])
    }

    fn path(&self, inside: &str) -> PathBuf {
        self.temp.path().join(inside)
    }

    fn home(&self) -> PathBuf {
        self.path("casa de Ñandú")
    }

    fn program(&self, name: &str, body: &str) {
        let path = self.path("bin").join(name);
        fs::write(&path, format!("#!/bin/sh\nPATH=/usr/bin:/bin\n{body}")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn around(&self, desktop: &str) -> Surroundings {
        Surroundings {
            home: self.home(),
            config_home: None,
            data_home: None,
            xcursor_path: None,
            xcursor_theme: None,
            desktop: desktop.into(),
            kde_version: None,
            graphical: true,
            path: self.path("bin").into(),
            system_icons: vec![self.path("system")],
            patience: Duration::from_secs(5),
        }
    }

    fn pack(&self, name: &str) -> Installed {
        self.pack_with(name, &[Role::Arrow])
    }

    fn library(&self) -> Library {
        Library::open(self.home().join(".local/share/Punterola/packs")).unwrap()
    }

    fn pack_with(&self, name: &str, roles: &[Role]) -> Installed {
        let image = Image::new(32, 32, (1, 1), vec![255; 32 * 32 * 4]).unwrap();
        let pointer = Pointer::still(Frame::new(vec![image]).unwrap());
        let pack = Pack {
            info: PackInfo {
                name: name.into(),
                ..PackInfo::default()
            },
            pointers: roles.iter().map(|role| (*role, pointer.clone())).collect(),
            ..Pack::default()
        };
        self.library().add(&pack).unwrap()
    }

    /// Wears a pack as the application does.
    fn wear(&self, system: &mut LinuxPointers, pack: &Installed) -> cursor_core::Result<u64> {
        let state = system.wardrobe().dress(pack, true)?;
        let history = History::open(self.path("history")).unwrap();
        history
            .apply(system, &pack.info.name, state, 0)
            .map(|c| c.id)
    }

    fn undo(&self, system: &mut LinuxPointers, id: u64) -> cursor_core::Result<()> {
        History::open(self.path("history"))
            .unwrap()
            .undo(system, id)
    }

    fn fake(&self, name: &str) -> Option<String> {
        fs::read_to_string(self.home().join("fake").join(name)).ok()
    }
}

fn now(system: &LinuxPointers, state: &State) -> State {
    let names: Vec<&str> = state.keys().map(String::as_str).collect();
    system.read(&names).unwrap()
}

fn value(state: &State) -> &Value {
    state.values().next().unwrap()
}

const SCHEMA: &str = "org.gnome.desktop.interface";

#[test]
fn gnome_goes_back_to_the_default_or_to_what_the_user_had() {
    // A value of the user that is the default one is still of the user, and `dconf` knows it.
    for had in [None, Some("'Mi tema de Ñandú\\'s'\n"), Some("'Adwaita'\n")] {
        let computer = Computer::gnome();
        if let Some(had) = had {
            fs::write(computer.home().join("fake").join(SCHEMA), had).unwrap();
        }
        let mut system = LinuxPointers::new(computer.around("ubuntu:GNOME")).unwrap();
        let pack = computer.pack("Peña azul");
        let id = computer.wear(&mut system, &pack).unwrap();

        let worn = system.wardrobe().dress(&pack, false).unwrap();
        assert_eq!(now(&system, &worn), worn);
        let Value::Text(theme) = value(&worn) else {
            panic!()
        };
        assert_eq!(computer.fake(SCHEMA), Some(format!("'{theme}'\n")));
        let installed = computer.home().join(".local/share/icons").join(theme);
        assert!(installed.join("cursors/left_ptr").exists());
        let index = fs::read_to_string(installed.join("index.theme")).unwrap();
        assert!(
            index.contains("Name=Peña azul\nInherits=Adwaita\n"),
            "{index}"
        );

        computer.undo(&mut system, id).unwrap();
        assert_eq!(computer.fake(SCHEMA).as_deref(), had);
    }
}

#[test]
fn without_dconf_the_default_is_still_given_back_as_default() {
    let computer = Computer::with(&[("gsettings", GSETTINGS)]);
    let mut system = LinuxPointers::new(computer.around("GNOME")).unwrap();
    let id = computer.wear(&mut system, &computer.pack("a")).unwrap();
    computer.undo(&mut system, id).unwrap();
    assert_eq!(computer.fake(SCHEMA), None);
}

#[test]
fn each_desktop_has_its_setting() {
    let computer = Computer::gnome();
    for (desktop, schema) in [
        ("X-Cinnamon", "org.cinnamon.desktop.interface"),
        ("MATE", "org.mate.peripherals-mouse"),
        ("Budgie:GNOME", SCHEMA),
    ] {
        let system = LinuxPointers::new(computer.around(desktop)).unwrap();
        assert_eq!(system.desktop(), Desktop::Gsettings(schema));
    }
}

#[test]
fn size_restores_an_unset_or_explicit_value_without_touching_the_theme() {
    for (desktop, schema) in [
        ("GNOME", "org.gnome.desktop.interface"),
        ("X-Cinnamon:GNOME", "org.cinnamon.desktop.interface"),
        ("MATE", "org.mate.peripherals-mouse"),
    ] {
        let computer = Computer::gnome();
        let mut system = LinuxPointers::new(computer.around(desktop)).unwrap();
        let chosen = format!("{schema}-size");
        let theme = computer.home().join("fake").join(schema);
        fs::write(&theme, "'Adwaita'\n").unwrap();
        let history = History::open(computer.path("history")).unwrap();
        for had in [None, Some("24\n")] {
            if let Some(had) = had {
                fs::write(computer.home().join("fake").join(&chosen), had).unwrap();
            }
            let (key, previous) = system.cursor_size().unwrap();
            assert_eq!(previous.as_deref(), had.map(str::trim_end));
            let state = State::from([(key, Value::Text("48".into()))]);
            let change = history.apply(&mut system, "Size", state, 0).unwrap();
            assert_eq!(computer.fake(&chosen).as_deref(), Some("48\n"));
            history.undo(&mut system, change.id).unwrap();
            assert_eq!(computer.fake(&chosen).as_deref(), had);
            assert_eq!(fs::read_to_string(&theme).unwrap(), "'Adwaita'\n");
        }
        fs::write(computer.home().join("fake/managed-size"), "24\n").unwrap();
        assert!(system.cursor_size().is_none());
    }
}

#[test]
fn kde_size_restores_the_original_value_and_notifies_plasma() {
    let computer = Computer::kde();
    let mut system = LinuxPointers::new(computer.around("KDE")).unwrap();
    let size = computer.home().join(".config/kcminputrc-size");
    fs::write(&size, "024\n").unwrap();
    let (key, previous) = system.cursor_size().unwrap();
    assert_eq!(previous.as_deref(), Some("024"));
    let history = History::open(computer.path("history")).unwrap();
    let change = history
        .apply(
            &mut system,
            "Size",
            State::from([(key, Value::Text("48".into()))]),
            0,
        )
        .unwrap();
    assert_eq!(fs::read_to_string(&size).unwrap(), "48\n");
    history.undo(&mut system, change.id).unwrap();
    assert_eq!(fs::read_to_string(size).unwrap(), "024\n");
    assert_eq!(computer.fake("signals").unwrap().lines().count(), 2);
}

#[test]
fn kde_is_told_and_goes_back() {
    for had in [None, Some("Tema con espacios y tíldes\n")] {
        let computer = Computer::kde();
        let file = computer.home().join(".config/kcminputrc");
        if let Some(had) = had {
            fs::write(&file, had).unwrap();
        }
        let mut system = LinuxPointers::new(computer.around("KDE")).unwrap();
        assert!(system.takes_effect_now());
        let id = computer.wear(&mut system, &computer.pack("a")).unwrap();
        assert!(
            fs::read_to_string(&file)
                .unwrap()
                .starts_with("punterola-a-")
        );
        computer.undo(&mut system, id).unwrap();
        assert_eq!(fs::read_to_string(&file).ok().as_deref(), had);
        let signal = "org.kde.KGlobalSettings.notifyChange int32:5\n";
        assert_eq!(computer.fake("signals"), Some(signal.repeat(2)));
    }
}

#[test]
fn another_session_uses_the_default_theme_and_gets_its_bytes_back() {
    // Not UTF-8 on purpose.
    let old: &[u8] = b"[Icon Theme]\r\nName=Ma\xf1ana\nInherits=other";
    for had in [None, Some(old)] {
        let computer = Computer::with(&[]);
        let file = computer.home().join(".icons/default/index.theme");
        if let Some(had) = had {
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, had).unwrap();
        }
        let mut system = LinuxPointers::new(computer.around("sway")).unwrap();
        assert!(!system.takes_effect_now());
        let id = computer.wear(&mut system, &computer.pack("a")).unwrap();
        let text = fs::read_to_string(&file).unwrap();
        assert!(text.contains("Inherits=punterola-a-"), "{text}");
        computer.undo(&mut system, id).unwrap();
        assert_eq!(fs::read(&file).ok().as_deref(), had);
    }
}

#[test]
fn undo_reports_the_missing_file_in_an_earlier_theme() {
    let computer = Computer::gnome();
    let mut system = LinuxPointers::new(computer.around("GNOME")).unwrap();
    let first = computer.pack("first");
    computer.wear(&mut system, &first).unwrap();
    let theme = system.wardrobe().dress(&first, false).unwrap();
    let Value::Text(name) = value(&theme) else {
        panic!()
    };
    let missing = computer
        .home()
        .join(".local/share/icons")
        .join(name)
        .join("cursors/default");
    let second = computer.pack("second");
    let id = computer.wear(&mut system, &second).unwrap();
    fs::remove_file(&missing).unwrap();
    assert!(
        matches!(computer.undo(&mut system, id), Err(Error::MissingResource(path)) if path == missing)
    );
    let state = system.wardrobe().dress(&second, false).unwrap();
    assert_eq!(now(&system, &state), state);
}

#[test]
fn legacy_theme_uses_the_removed_card_to_detect_a_whole_missing_role() {
    let computer = Computer::gnome();
    let mut system = LinuxPointers::new(computer.around("GNOME")).unwrap();
    let first = computer.pack_with("first", &[Role::Arrow, Role::Wait]);
    computer.wear(&mut system, &first).unwrap();
    let before = system.wardrobe().dress(&first, false).unwrap();
    let Value::Text(name) = value(&before) else {
        panic!()
    };
    let icons = computer.home().join(".local/share/icons");
    let legacy = name.replacen("punterola-", "curseta-", 1);
    let theme = icons.join(&legacy);
    fs::rename(icons.join(name), &theme).unwrap();
    fs::remove_file(theme.join(".punterola")).unwrap();
    fs::write(
        computer.home().join("fake").join(SCHEMA),
        format!("'{legacy}'\n"),
    )
    .unwrap();
    fs::write(
        theme.join(".curseta"),
        first.folder.file_name().unwrap().as_encoded_bytes(),
    )
    .unwrap();
    computer.library().remove(&first).unwrap();
    let old_packs = computer.home().join(".local/share/Curseta/packs");
    fs::create_dir_all(&old_packs).unwrap();
    fs::rename(
        &first.folder,
        old_packs.join(first.folder.file_name().unwrap()),
    )
    .unwrap();
    assert!(system.matches_pack(&first, &now(&system, &before), &before));
    let second = computer.pack("second");
    let id = computer.wear(&mut system, &second).unwrap();
    for alias in cursor_core::linux_theme::names(Role::Arrow) {
        fs::remove_file(theme.join("cursors").join(alias)).unwrap();
    }
    assert!(matches!(
        computer.undo(&mut system, id),
        Err(Error::MissingResource(path)) if path == theme.join("cursors/default")
    ));
}

#[test]
fn what_somebody_else_changed_is_left() {
    let computer = Computer::gnome();
    let mut system = LinuxPointers::new(computer.around("GNOME")).unwrap();
    let id = computer.wear(&mut system, &computer.pack("a")).unwrap();
    let kept = computer.home().join("fake").join(SCHEMA);
    fs::write(&kept, "'other'\n").unwrap();
    assert!(matches!(
        computer.undo(&mut system, id),
        Err(Error::Conflict)
    ));
    assert_eq!(computer.fake(SCHEMA).as_deref(), Some("'other'\n"));
}

#[test]
fn a_failure_in_the_middle_leaves_it_as_it_was() {
    let computer = Computer::gnome();
    let mut system = LinuxPointers::new(computer.around("GNOME")).unwrap();
    fs::write(computer.home().join("fake/broken"), "").unwrap();
    assert!(computer.wear(&mut system, &computer.pack("a")).is_err());
    assert_eq!(computer.fake(SCHEMA), None);

    drop(computer);
    let computer = Computer::kde();
    let file = computer.home().join(".config/kcminputrc");
    fs::write(&file, "before\n").unwrap();
    let mut system = LinuxPointers::new(computer.around("KDE")).unwrap();
    fs::write(computer.home().join("fake/broken"), "").unwrap();
    assert!(computer.wear(&mut system, &computer.pack("a")).is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), "before\n");
}

#[test]
fn a_theme_that_was_there_is_not_touched() {
    let computer = Computer::gnome();
    let system = LinuxPointers::new(computer.around("GNOME")).unwrap();
    let pack = computer.pack("a");
    let wanted = system.wardrobe().dress(&pack, false).unwrap();
    let Value::Text(name) = value(&wanted) else {
        panic!()
    };
    // Looking at what is worn writes nothing.
    assert!(!computer.home().join(".local/share/icons").exists());

    let theirs = computer.home().join(".icons").join(name);
    fs::create_dir_all(&theirs).unwrap();
    fs::write(theirs.join("index.theme"), "theirs").unwrap();
    let state = system.wardrobe().dress(&pack, true).unwrap();
    assert_eq!(value(&state), &Value::Text(format!("{name}-2")));
    assert_eq!(fs::read(theirs.join("index.theme")).unwrap(), b"theirs");
    assert_eq!(fs::read_dir(&theirs).unwrap().count(), 1);
    // Asking again gives the same one.
    assert_eq!(system.wardrobe().dress(&pack, true).unwrap(), state);
}

#[test]
fn themes_go_where_programs_look() {
    let computer = Computer::gnome();
    let pack = computer.pack("a");
    let installed_in = |around: Surroundings, folder: PathBuf| {
        let system = LinuxPointers::new(around).unwrap();
        let state = system.wardrobe().dress(&pack, true).unwrap();
        let Value::Text(name) = value(&state) else {
            panic!()
        };
        assert!(folder.join(name).join("cursors").is_dir(), "{folder:?}");
    };
    let mut around = computer.around("GNOME");
    around.data_home = Some(computer.home().join("data"));
    installed_in(around, computer.home().join(".icons"));
    let mut around = computer.around("GNOME");
    around.xcursor_path = Some("/usr/share/icons:~/mine".into());
    installed_in(around, computer.home().join("mine"));
}

#[test]
fn xfce_restores_an_unset_empty_or_named_theme() {
    for had in [None, Some("\n"), Some("Mi tema de Ñandú's\n")] {
        let computer = Computer::xfce();
        let path = computer.home().join("fake/xfce-theme");
        if let Some(had) = had {
            fs::write(&path, had).unwrap();
        }
        let mut system = LinuxPointers::new(computer.around("XFCE:GNOME")).unwrap();
        assert_eq!(system.desktop(), Desktop::Xfce);
        let id = computer.wear(&mut system, &computer.pack("a")).unwrap();
        assert!(
            computer
                .fake("xfce-theme")
                .unwrap()
                .starts_with("punterola-")
        );
        computer.undo(&mut system, id).unwrap();
        assert_eq!(computer.fake("xfce-theme").as_deref(), had);
    }
}

#[test]
fn xfce_rolls_back_a_failed_write_and_keeps_external_changes() {
    let computer = Computer::xfce();
    let path = computer.home().join("fake/xfce-theme");
    let mut system = LinuxPointers::new(computer.around("X-XFCE")).unwrap();
    let pack = computer.pack("a");
    fs::write(computer.home().join("fake/broken"), "").unwrap();
    assert!(computer.wear(&mut system, &pack).is_err());
    assert!(!path.exists());
    let id = computer.wear(&mut system, &pack).unwrap();
    fs::write(&path, "other\n").unwrap();
    assert!(matches!(
        computer.undo(&mut system, id),
        Err(Error::Conflict)
    ));
    assert_eq!(fs::read_to_string(&path).unwrap(), "other\n");
    fs::write(computer.home().join("fake/disconnected"), "").unwrap();
    assert!(computer.wear(&mut system, &pack).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "other\n");
}

#[test]
fn xfce_size_uses_history_and_refuses_a_locked_or_noninteger_setting() {
    let computer = Computer::xfce();
    let mut system = LinuxPointers::new(computer.around("XFCE")).unwrap();
    let (key, chosen) = system.cursor_size().unwrap();
    assert_eq!(key, "xfce:CursorThemeSize");
    assert_eq!(chosen, None);

    let history = History::open(computer.path("history")).unwrap();
    let size = |value: &str| State::from([(key.clone(), Value::Text(value.into()))]);
    let change = history.apply(&mut system, "size", size("48"), 0).unwrap();
    assert_eq!(system.cursor_size(), Some((key.clone(), Some("48".into()))));
    history.undo(&mut system, change.id).unwrap();
    assert!(!computer.home().join("fake/xfce-size").exists());

    let path = computer.home().join("fake/xfce-size");
    fs::write(&path, "24\n").unwrap();
    let change = history.apply(&mut system, "size", size("48"), 1).unwrap();
    fs::write(&path, "32\n").unwrap();
    assert!(matches!(
        history.undo(&mut system, change.id),
        Err(Error::Conflict)
    ));
    assert_eq!(fs::read_to_string(&path).unwrap(), "32\n");

    fs::write(&path, "wrong\n").unwrap();
    assert!(system.cursor_size().is_none());
    fs::write(&path, "24\n").unwrap();
    fs::write(computer.home().join("fake/locked-size"), "").unwrap();
    assert!(system.cursor_size().is_none());
}

#[test]
fn xfce_caches_system_defaults_only_when_present_and_resets_matching_values() {
    let computer = Computer::xfce();
    let system = LinuxPointers::new(computer.around("XFCE")).unwrap();
    assert_eq!(
        system.read(&["xfce:CursorThemeName"]).unwrap()["xfce:CursorThemeName"],
        Value::Missing
    );
    assert_eq!(
        system.cursor_size(),
        Some(("xfce:CursorThemeSize".into(), None))
    );
    assert_eq!(computer.fake("system-queries"), None);

    fs::write(computer.home().join("fake/xfce-system-theme"), "\n").unwrap();
    fs::write(computer.home().join("fake/xfce-system-size"), "0\n").unwrap();
    let mut system = LinuxPointers::new(computer.around("XFCE")).unwrap();
    let history = History::open(computer.path("history")).unwrap();

    for explicit in [false, true] {
        if explicit {
            fs::write(computer.home().join("fake/xfce-theme"), "\n").unwrap();
            fs::write(computer.home().join("fake/xfce-size"), "0\n").unwrap();
        }
        assert_eq!(
            system.read(&["xfce:CursorThemeName"]).unwrap()["xfce:CursorThemeName"],
            Value::Missing
        );
        assert_eq!(
            system.cursor_size(),
            Some(("xfce:CursorThemeSize".into(), None))
        );
        let id = computer.wear(&mut system, &computer.pack("a")).unwrap();
        computer.undo(&mut system, id).unwrap();
        assert_eq!(computer.fake("xfce-theme"), None);

        let size = State::from([("xfce:CursorThemeSize".into(), Value::Text("48".into()))]);
        let change = history.apply(&mut system, "size", size, 0).unwrap();
        history.undo(&mut system, change.id).unwrap();
        assert_eq!(computer.fake("xfce-size"), None);
    }

    // At most one system-layer query per property for the whole session.
    assert_eq!(computer.fake("system-queries").unwrap().lines().count(), 2);
}

#[test]
fn xfce_works_without_dbus_run_session_and_undoes_legacy_records() {
    let computer = Computer::with(&[("xfconf-query", XFCONF), ("gdbus", XFCE_DBUS)]);
    fs::write(computer.home().join("fake/xfce-system-theme"), "\n").unwrap();

    // Without dbus-run-session, Xfce falls back to reading the current value directly,
    // which also reproduces pre-inheritance history records (`before = Text("")`).
    let mut legacy = LinuxPointers::new(computer.around("XFCE")).unwrap();
    assert_eq!(
        legacy.read(&["xfce:CursorThemeName"]).unwrap()["xfce:CursorThemeName"],
        Value::Text(String::new())
    );
    let pack = computer.pack("a");
    let first = computer.wear(&mut legacy, &pack).unwrap();
    let second = computer.wear(&mut legacy, &computer.pack("b")).unwrap();
    computer.undo(&mut legacy, second).unwrap();

    // With dbus-run-session available, the legacy record still undoes cleanly.
    computer.program("dbus-run-session", PRIVATE_BUS);
    let mut modern = LinuxPointers::new(computer.around("XFCE")).unwrap();
    computer.undo(&mut modern, first).unwrap();
    assert_eq!(computer.fake("xfce-theme").as_deref(), Some("\n"));

    // A fresh session still sees the inherited value as unset, and detects conflicts on legacy undo.
    let fresh = LinuxPointers::new(computer.around("XFCE")).unwrap();
    assert_eq!(
        fresh.read(&["xfce:CursorThemeName"]).unwrap()["xfce:CursorThemeName"],
        Value::Missing
    );
}

#[test]
fn without_a_desktop_that_can_be_changed_nothing_is_touched() {
    let computer = Computer::with(&[]);
    let refusal = |around: Surroundings| LinuxPointers::new(around).err().unwrap().to_string();
    assert!(refusal(computer.around("XFCE")).contains("xfconf-query"));
    assert!(refusal(computer.around("GNOME")).contains("gsettings"));
    assert!(refusal(computer.around("KDE")).contains("kreadconfig"));
    let mut around = computer.around("");
    around.graphical = false;
    assert!(refusal(around).contains("no graphical desktop"));
    let mut around = computer.around("sway");
    around.xcursor_theme = Some("Adwaita".into());
    assert!(refusal(around).contains("XCURSOR_THEME"));
    // A default theme that wins over the one that could be written.
    fs::create_dir_all(computer.home().join(".local/share/icons/default/cursors")).unwrap();
    assert!(refusal(computer.around("sway")).contains("comes before"));
    assert!(!computer.home().join(".icons").exists());
}

#[test]
fn a_link_is_not_replaced() {
    let computer = Computer::with(&[]);
    let folder = computer.home().join(".icons/default");
    fs::create_dir_all(&folder).unwrap();
    std::os::unix::fs::symlink("/nonexistent", folder.join("index.theme")).unwrap();
    assert!(LinuxPointers::new(computer.around("sway")).is_err());
}

#[test]
fn a_program_that_hangs_is_not_waited_for() {
    let computer = Computer::with(&[("gsettings", "exec sleep 20\n")]);
    let mut around = computer.around("GNOME");
    around.patience = Duration::from_millis(200);
    let began = std::time::Instant::now();
    let refusal = LinuxPointers::new(around).err().unwrap().to_string();
    assert!(refusal.contains("in time"), "{refusal}");
    assert!(began.elapsed() < Duration::from_secs(5));
}

#[test]
fn xfce_works_without_gdbus() {
    let computer = Computer::with(&[("xfconf-query", XFCONF)]);
    let mut system = LinuxPointers::new(computer.around("XFCE")).unwrap();
    let (key, _) = system.cursor_size().unwrap();
    let history = History::open(computer.path("history")).unwrap();
    let size = State::from([(key.clone(), Value::Text("48".into()))]);
    let change = history.apply(&mut system, "size", size, 0).unwrap();
    assert_eq!(system.cursor_size(), Some((key, Some("48".into()))));
    history.undo(&mut system, change.id).unwrap();
    assert!(!computer.home().join("fake/xfce-size").exists());
}
