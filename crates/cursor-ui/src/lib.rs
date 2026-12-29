//! Curseta: the pointer packs of the user, how they look, and one click to wear them or to go back.

pub mod art;
mod look;
mod picture;
mod view;
mod words;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use cursor_core::concept::Concept;
use cursor_core::history::{Change, History, Phase};
use cursor_core::library::{Installed, Library};
use cursor_core::system::PointerSystem;
use cursor_core::{Pack, Result, Role, write};
use iced::widget::image::Handle;
use iced::{Point, Subscription, Task, Theme, event, window};
use serde::{Deserialize, Serialize};

pub use look::Surface;
pub use picture::Backdrop;
pub use view::view;
pub use words::Lang;

use look::Look;
use picture::Picture;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    /// Every pack.
    Library,
    /// The 17 pointers of one.
    Pack,
    Catalogue,
    History,
    Concept,
    Settings,
}

#[derive(Clone, Debug)]
pub enum Message {
    PickFile,
    PickFolder,
    Bring(Option<PathBuf>),
    Brought(std::result::Result<Vec<PathBuf>, String>),
    Hover(bool),
    Select(usize),
    Go(Page),
    Backdrop(Backdrop),
    Side(u32),
    Hotspot(bool),
    Language(Lang),
    Theme(Surface),
    Trying(bool),
    /// The pointer that a place of the rehearsal asks for.
    Zone(Role),
    Moved(Option<Point>),
    Tick(u64),
    Front(bool),
    Wear,
    Undo(u64),
    GoBefore(u64),
    Quiet,
    Open(String),
    ConceptRole(Role),
    ConceptColour(&'static str, &'static str),
    ConceptBorder(f32),
    ConceptShadow(f32),
    ConceptSave,
    ConceptSaveIn(Option<PathBuf>),
}

/// What the user chose, kept for the next time.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Taste {
    lang: Lang,
    #[serde(default)]
    surface: Surface,
}

pub struct App {
    pub(crate) lang: Lang,
    pub(crate) surface: Surface,
    pub(crate) look: Look,
    taste: PathBuf,
    pub(crate) trying: bool,
    pub(crate) zone: Role,
    pub(crate) place: Option<Point>,
    library: Library,
    root: PathBuf,
    history: History,
    system: Box<dyn PointerSystem>,
    /// Whether the pointers are those of this computer or only a rehearsal.
    pub(crate) real: bool,
    pub(crate) packs: Vec<Installed>,
    pub(crate) faces: Vec<Vec<Handle>>,
    pub(crate) selected: Option<usize>,
    pub(crate) shown: BTreeMap<Role, Picture>,
    pub(crate) worn: Option<PathBuf>,
    pub(crate) changes: Vec<Change>,
    pub(crate) page: Page,
    pub(crate) backdrop: Backdrop,
    pub(crate) side: u32,
    pub(crate) hotspot: bool,
    pub(crate) hover: bool,
    pub(crate) busy: bool,
    pub(crate) clock: u64,
    /// Behind other windows nobody looks, and nothing moves.
    front: bool,
    /// Something that happened, whether it is bad, and the change that can be taken back from there.
    pub(crate) notice: Option<(String, bool, Option<u64>)>,
    pub(crate) concept: Concept,
    pub(crate) concept_shown: Option<Picture>,
}

impl App {
    /// `root` is the folder of Curseta. Everything that it keeps is there.
    pub fn new(
        root: &Path,
        system: Box<dyn PointerSystem>,
        real: bool,
        lang: Lang,
    ) -> Result<Self> {
        let taste = root.join("settings.json");
        let kept = std::fs::read(&taste)
            .ok()
            .and_then(|d| serde_json::from_slice::<Taste>(&d).ok())
            .unwrap_or(Taste {
                lang,
                surface: Surface::default(),
            });
        let mut app = Self {
            lang: kept.lang,
            surface: kept.surface,
            look: Look::of(kept.surface),
            taste,
            trying: false,
            zone: Role::Arrow,
            place: None,
            library: Library::open(root.join("packs"))?,
            root: root.join("packs"),
            history: History::open(root.join("history"))?,
            system,
            real,
            packs: Vec::new(),
            faces: Vec::new(),
            selected: None,
            shown: BTreeMap::new(),
            worn: None,
            changes: Vec::new(),
            page: Page::Library,
            backdrop: Backdrop::Dark,
            side: 48,
            hotspot: false,
            hover: false,
            busy: false,
            clock: 0,
            front: true,
            notice: None,
            concept: Concept::sample(Role::Arrow),
            concept_shown: None,
        };
        app.reload();
        let worn = app
            .packs
            .iter()
            .position(|p| Some(&p.folder) == app.worn.as_ref());
        app.select(worn.or((!app.packs.is_empty()).then_some(0)));
        Ok(app)
    }

    pub fn theme(&self) -> Theme {
        self.look.theme()
    }

    fn fail(&mut self, error: &cursor_core::Error) {
        self.notice = Some((self.lang.error(error), true, None));
    }

    /// Looks again at the packs, the history and what the desktop has now.
    fn reload(&mut self) {
        match self.library.list() {
            Ok(packs) => self.packs = packs,
            Err(e) => self.fail(&e),
        }
        // Four of each pack, still and small, are enough to know it. The whole pack is only kept while it is the chosen one.
        self.faces = self
            .packs
            .iter()
            .map(|p| {
                [Role::Arrow, Role::Hand, Role::Wait, Role::IBeam]
                    .into_iter()
                    .filter_map(|role| p.pointer(role))
                    .filter_map(|p| picture::still(&p, 64))
                    .collect()
            })
            .collect();
        match self.history.list() {
            Ok(changes) => self.changes = changes,
            Err(e) => self.fail(&e),
        }
        self.worn = self
            .packs
            .iter()
            .find(|p| {
                p.windows_state()
                    .and_then(|state| {
                        let names: Vec<&str> = state.keys().map(String::as_str).collect();
                        Ok(self.system.read(&names)? == state)
                    })
                    .unwrap_or(false)
            })
            .map(|p| p.folder.clone());
    }

    fn select(&mut self, index: Option<usize>) {
        self.selected = index;
        self.shown.clear();
        let Some(pack) = index.and_then(|i| self.packs.get(i)) else {
            return;
        };
        match pack.pointers() {
            Ok(pointers) => {
                self.shown = pointers
                    .into_iter()
                    .map(|(r, p)| (r, Picture::new(p, self.side, self.backdrop, self.hotspot)))
                    .collect()
            }
            Err(e) => self.fail(&e),
        }
    }

    fn paint(&mut self) {
        for picture in self.shown.values_mut().chain(&mut self.concept_shown) {
            picture.paint(self.side, self.backdrop, self.hotspot);
        }
    }

    fn draw_concept(&mut self) {
        match self.concept.draw(&[32, 48, 64, 96]) {
            Ok(pointer) => {
                self.concept_shown = Some(Picture::new(
                    pointer,
                    self.side,
                    self.backdrop,
                    self.hotspot,
                ))
            }
            Err(e) => self.fail(&e),
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::PickFile => {
                let dialog = rfd::AsyncFileDialog::new()
                    .add_filter("Pack", &["zip", "tar", "gz", "xz", "bz2", "tgz"]);
                return Task::perform(
                    async move { dialog.pick_file().await.map(|f| f.path().to_owned()) },
                    Message::Bring,
                );
            }
            Message::PickFolder => {
                return Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .pick_folder()
                            .await
                            .map(|f| f.path().to_owned())
                    },
                    Message::Bring,
                );
            }
            Message::Bring(None) => self.hover = false,
            Message::Bring(Some(path)) => {
                (self.hover, self.busy, self.notice) = (false, true, None);
                let (root, lang) = (self.root.clone(), self.lang);
                return Task::perform(
                    async move { bring(&path, &root).map_err(|e| lang.error(&e)) },
                    Message::Brought,
                );
            }
            Message::Brought(result) => {
                self.busy = false;
                match result {
                    Ok(folders) => {
                        self.reload();
                        self.page = Page::Library;
                        let first = self.packs.iter().position(|p| folders.contains(&p.folder));
                        self.select(first);
                        let text = if folders.len() == 1 {
                            self.lang.t("Pack añadido.", "Pack added.").to_owned()
                        } else {
                            format!(
                                "{} {}",
                                folders.len(),
                                self.lang.t("packs añadidos.", "packs added.")
                            )
                        };
                        self.notice = Some((text, false, None));
                    }
                    Err(text) => self.notice = Some((text, true, None)),
                }
            }
            Message::Hover(on) => self.hover = on,
            // The first time chooses and the second one opens.
            Message::Select(index)
                if self.selected == Some(index) && self.page == Page::Library =>
            {
                self.page = Page::Pack
            }
            Message::Select(index) => self.select(Some(index)),
            Message::Theme(surface) => {
                (self.surface, self.look) = (surface, Look::of(surface));
                self.remember();
            }
            Message::Trying(on) => (self.trying, self.zone, self.place) = (on, Role::Arrow, None),
            Message::Zone(role) => self.zone = role,
            Message::Moved(place) => self.place = place,
            Message::Go(page) => {
                self.page = page;
                if page == Page::Concept && self.concept_shown.is_none() {
                    self.draw_concept();
                }
            }
            Message::Backdrop(backdrop) => {
                self.backdrop = backdrop;
                self.paint();
            }
            Message::Side(side) => {
                self.side = side;
                self.paint();
            }
            Message::Hotspot(on) => {
                self.hotspot = on;
                self.paint();
            }
            // What was said in the other language is not worth translating.
            Message::Language(lang) => {
                (self.lang, self.notice) = (lang, None);
                self.remember();
            }
            Message::Tick(beat) => self.clock = self.clock.wrapping_add(beat),
            Message::Front(on) => self.front = on,
            Message::Wear => self.wear(),
            Message::Undo(id) => {
                let result = self.history.undo(self.system.as_mut(), id).map(|()| 1);
                self.went_back(result);
            }
            Message::GoBefore(id) => {
                let result = self.history.go_before(self.system.as_mut(), id);
                self.went_back(result);
            }
            Message::Quiet => self.notice = None,
            Message::Open(page) => {
                // The address may come from a pack, so it can only be a page.
                if page.starts_with("https://")
                    && let Err(e) = open::that_detached(&page)
                {
                    self.notice = Some((e.to_string(), true, None));
                }
            }
            Message::ConceptRole(role) => {
                let sample = Concept::sample(role);
                (self.concept.role, self.concept.hotspot) = (sample.role, sample.hotspot);
                self.draw_concept();
            }
            Message::ConceptColour(top, bottom) => {
                self.concept.fill = [top.into(), bottom.into()];
                self.draw_concept();
            }
            Message::ConceptBorder(width) => {
                self.concept.border_width = width;
                self.draw_concept();
            }
            Message::ConceptShadow(shadow) => {
                self.concept.shadow = shadow;
                self.draw_concept();
            }
            Message::ConceptSave => {
                return Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .pick_folder()
                            .await
                            .map(|f| f.path().to_owned())
                    },
                    Message::ConceptSaveIn,
                );
            }
            Message::ConceptSaveIn(None) => {}
            Message::ConceptSaveIn(Some(folder)) => match save(&self.concept, &folder) {
                Ok(path) => {
                    self.notice = Some((
                        format!("{} {}", self.lang.t("Guardado:", "Saved:"), path.display()),
                        false,
                        None,
                    ))
                }
                Err(e) => self.fail(&e),
            },
        }
        Task::none()
    }

    fn remember(&mut self) {
        let taste = Taste {
            lang: self.lang,
            surface: self.surface,
        };
        let kept = serde_json::to_vec(&taste)
            .map_err(cursor_core::Error::from)
            .and_then(|d| cursor_core::history::write_whole(&self.taste, &d));
        if let Err(e) = kept {
            self.fail(&e);
        }
    }

    fn wear(&mut self) {
        let Some(pack) = self.selected.and_then(|i| self.packs.get(i)) else {
            return;
        };
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_secs();
        let done = pack.windows_state().and_then(|state| {
            self.history
                .apply(self.system.as_mut(), &pack.info.name, state, now)
        });
        self.reload();
        match done {
            Ok(change) => {
                self.notice = Some((
                    format!(
                        "{} {}",
                        self.lang.t("Ahora llevas", "You are wearing"),
                        change.title
                    ),
                    false,
                    Some(change.id),
                ))
            }
            Err(e) => self.fail(&e),
        }
    }

    fn went_back(&mut self, result: Result<usize>) {
        self.reload();
        match result {
            Ok(_) => {
                self.notice = Some((
                    self.lang
                        .t(
                            "Los cursores vuelven a estar como antes.",
                            "The pointers are as they were before.",
                        )
                        .into(),
                    false,
                    None,
                ))
            }
            Err(e) => self.fail(&e),
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        // As often as the fastest of the pointers that are seen changes, and not more.
        let fastest = match self.page {
            Page::Pack => self.shown.values().filter_map(Picture::beat).min(),
            Page::Concept => self.concept_shown.as_ref().and_then(Picture::beat),
            _ => None,
        };
        let beat = fastest.filter(|_| self.front).map(|ms| ms.max(33));
        let drops = event::listen_with(|event, _, _| match event {
            iced::Event::Window(window::Event::FileDropped(path)) => {
                Some(Message::Bring(Some(path)))
            }
            iced::Event::Window(window::Event::FileHovered(_)) => Some(Message::Hover(true)),
            iced::Event::Window(window::Event::FilesHoveredLeft) => Some(Message::Hover(false)),
            iced::Event::Window(window::Event::Focused) => Some(Message::Front(true)),
            iced::Event::Window(window::Event::Unfocused) => Some(Message::Front(false)),
            _ => None,
        });
        let clock = beat.map_or_else(Subscription::none, |ms| {
            iced::time::every(Duration::from_millis(ms))
                .with(ms)
                .map(|(ms, _)| Message::Tick(ms))
        });
        Subscription::batch([drops, clock])
    }

    /// The last change that is still in place.
    pub(crate) fn last(&self) -> Option<&Change> {
        self.changes.iter().find(|c| c.phase == Phase::Applied)
    }
}

fn bring(path: &Path, library: &Path) -> Result<Vec<PathBuf>> {
    let library = Library::open(library)?;
    Pack::open(path)?
        .iter()
        .map(|pack| Ok(library.add(pack)?.folder))
        .collect()
}

/// A new file, never over another one.
fn save(concept: &Concept, folder: &Path) -> Result<PathBuf> {
    let pointer = concept.draw(&[32, 48, 64, 96])?;
    let (name, kind) = (
        concept.role.name(),
        if pointer.is_animated() { "ani" } else { "cur" },
    );
    let data = write(&pointer)?;
    let mut path = folder.join(format!("{name}.{kind}"));
    let mut number = 2;
    loop {
        match std::fs::File::create_new(&path)
            .and_then(|mut f| std::io::Write::write_all(&mut f, &data))
        {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                path = folder.join(format!("{name} {number}.{kind}"))
            }
            Err(source) => return Err(cursor_core::Error::Io { path, source }),
        }
        number += 1;
    }
}
