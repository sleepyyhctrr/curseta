//! `punterola`: looks at pointers and packs, and rehearses the time machine. It never changes the pointers of this computer.

mod included;

use std::path::Path;
use std::time::Instant;

use cursor_core::catalogue;
use cursor_core::concept::Concept;
use cursor_core::history::History;
use cursor_core::library::Library;
use cursor_core::system::{MemorySystem, State, Value};
use cursor_core::{Pack, PackInfo, Pointer, Role, read, write};

type Outcome = Result<(), Box<dyn std::error::Error>>;

const SIZES: [u32; 4] = [32, 48, 64, 96];
const HELP: &str = "punterola <command>

  inspect <file>            Format, sizes, hotspot and durations of a .cur, .ani or XCursor
  pack <pack>               What packs there are in a download or a folder
  import <pack> <library>   Keeps those packs in a library, in the form of Windows
  concept <json> <folder>   Draws a set of concepts and saves it as .cur and .ani
  rehearse <pack>           Applies and takes back a pack on a desktop that only exists in memory
  normalize-pack <pack> <license> <folder>   Converts an included pack and renders its faces
  bench                     Draws and encodes 15 pointers in four sizes, ten times";

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let outcome = match args.as_slice() {
        ["inspect", file] => inspect(Path::new(file)),
        ["pack", folder] => pack(Path::new(folder)),
        ["import", folder, library] => import(Path::new(folder), Path::new(library)),
        ["concept", json, folder] => concept(Path::new(json), Path::new(folder)),
        ["rehearse", folder] => rehearse(Path::new(folder)),
        ["normalize-pack", source, license, folder] => {
            included::convert(Path::new(source), Path::new(license), Path::new(folder))
        }
        ["bench"] => bench(),
        ["help" | "--help" | "-h"] => {
            println!("{HELP}");
            Ok(())
        }
        _ => {
            eprintln!("{HELP}");
            return 2.into();
        }
    };
    match outcome {
        Ok(()) => 0.into(),
        Err(error) => {
            eprintln!("punterola: {error}");
            1.into()
        }
    }
}

fn load(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn inspect(path: &Path) -> Outcome {
    let data = load(path)?;
    let pointer = read(&data)?;
    let format = match &data[..4] {
        b"RIFF" => ".ani",
        b"Xcur" => "XCursor",
        _ => ".cur",
    };
    println!(
        "{format}, {} frames, {} steps, {} bytes",
        pointer.frames().len(),
        pointer.steps().len(),
        data.len()
    );
    for image in pointer.frames().first().map_or(&[][..], |f| f.images()) {
        let (x, y) = image.hotspot();
        println!(
            "  {}x{} hotspot ({x}, {y}){}",
            image.width(),
            image.height(),
            if image.inverts {
                ", inverts the screen"
            } else {
                ""
            }
        );
    }
    if pointer.is_animated() {
        let total: u32 = pointer.steps().iter().map(|s| s.jiffies).sum();
        println!("  one round takes {} ms", total * 1000 / 60);
    }
    Ok(())
}

fn describe(pack: &Pack) {
    let info = &pack.info;
    println!(
        "{}\n  author: {}\n  licence: {}",
        info.name,
        info.author.as_deref().unwrap_or("unknown"),
        info.license.as_deref().unwrap_or("unknown")
    );
    if let Some(known) = catalogue::by_name(&info.name).filter(|_| info.license.is_none()) {
        println!(
            "  by its name it may be {} by {}, {}: {}",
            known.name,
            known.author,
            known.license.as_deref().unwrap_or("licence not checked"),
            known.page
        );
    }
    println!(
        "  {} of {} roles: {}",
        pack.pointers.len(),
        Role::ALL.len(),
        pack.pointers
            .keys()
            .map(|r| r.name())
            .collect::<Vec<_>>()
            .join(", ")
    );
    for (file, problem) in &pack.problems {
        println!("  {file}: {problem}");
    }
}

fn pack(folder: &Path) -> Outcome {
    Pack::open(folder)?.iter().for_each(describe);
    Ok(())
}

fn import(folder: &Path, library: &Path) -> Outcome {
    let library = Library::open(library)?;
    for pack in Pack::open(folder)? {
        println!("{}", library.add(&pack)?.folder.display());
    }
    Ok(())
}

fn concept(json: &Path, folder: &Path) -> Outcome {
    let concepts: Vec<Concept> = serde_json::from_slice(&load(json)?)?;
    std::fs::create_dir_all(folder)?;
    for concept in concepts {
        let pointer = concept.draw(&SIZES)?;
        let path = folder.join(format!(
            "{}.{}",
            concept.role.name(),
            if pointer.is_animated() { "ani" } else { "cur" }
        ));
        // Whatever was there with that name may be of somebody.
        let mut file =
            std::fs::File::create_new(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        std::io::Write::write_all(&mut file, &write(&pointer)?)?;
        println!("{}", path.display());
    }
    Ok(())
}

fn rehearse(folder: &Path) -> Outcome {
    // Everything goes to a folder of its own, which is taken away at the end.
    let place = std::env::temp_dir().join(format!("punterola-rehearsal-{}", std::process::id()));
    std::fs::create_dir(&place)?;
    let result = rehearse_in(folder, &place);
    std::fs::remove_dir_all(&place)?;
    result
}

fn rehearse_in(folder: &Path, place: &Path) -> Outcome {
    let (library, history) = (
        Library::open(place.join("packs"))?,
        History::open(place.join("history"))?,
    );
    let arrow = Value::Expand(r"%SystemRoot%\cursors\aero_arrow.cur".into());
    let mut desktop = MemorySystem {
        state: State::from([("Arrow".into(), arrow)]),
        ..MemorySystem::default()
    };
    let before = desktop.state.clone();
    let mut first = None;
    for (time, pack) in (0..).zip(Pack::open(folder)?) {
        let kept = library.add(&pack)?;
        let change = history.apply(&mut desktop, &kept.info.name, kept.windows_state()?, time)?;
        println!("{}. {} applied", change.id, change.title);
        first = first.or(Some(change.id));
    }
    if let Some(first) = first {
        println!("{} taken back", history.go_before(&mut desktop, first)?);
    }
    if desktop.state != before {
        return Err("the desktop is not as it was".into());
    }
    println!("the desktop is exactly as it was");
    Ok(())
}

fn bench() -> Outcome {
    let roles = [
        Role::Arrow,
        Role::Hand,
        Role::IBeam,
        Role::SizeAll,
        Role::Crosshair,
    ];
    let mut times = Vec::new();
    let mut size = 0;
    for _ in 0..10 {
        let start = Instant::now();
        let mut pointers: Vec<(Role, Pointer)> = Vec::new();
        for (role, look) in Role::ALL
            .into_iter()
            .take(15)
            .zip(roles.into_iter().cycle())
        {
            // One of them moves, as in most packs.
            let look = if role == Role::Wait { Role::Wait } else { look };
            pointers.push((role, Concept::sample(look).draw(&SIZES)?));
        }
        let info = PackInfo {
            name: "bench".into(),
            ..PackInfo::default()
        };
        let pack = Pack {
            info,
            pointers: pointers.into_iter().collect(),
            ..Pack::default()
        };
        size = 0;
        for pointer in pack.pointers.values() {
            size += write(pointer)?.len();
        }
        times.push(start.elapsed());
    }
    times.sort();
    println!(
        "15 pointers, 4 sizes, one of 24 frames: {:.1} ms (median of 10), {:.1} ms the best, {} KB",
        times[5].as_secs_f64() * 1e3,
        times[0].as_secs_f64() * 1e3,
        size / 1024
    );
    Ok(())
}
