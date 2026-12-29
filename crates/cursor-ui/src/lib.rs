//! Punterola: the pointer packs of the user, how they look, and one click to wear them or to go back.

pub mod art;
mod look;
mod picture;
mod view;
mod words;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use cursor_core::catalogue::{self, Known, Style};
use cursor_core::collection::{Collection, Included};
use cursor_core::concept::Concept;
use cursor_core::history::{Change, History, HistoryReport, Phase};
use cursor_core::library::{Installed, Library, PackDetails, PreparedPack};
use cursor_core::system::{PointerSystem, State, Value};
use cursor_core::{Pack, Result, Role, together, write};
use iced::futures::channel::oneshot::{self, Receiver};
use iced::widget::image::Handle;
use iced::{Point, Subscription, Task, Theme, event, keyboard, window};
use serde::{Deserialize, Serialize};

pub use look::{Accent, Surface};
pub use picture::Backdrop;
pub use view::view;
pub use words::Lang;

use look::Look;
use picture::Picture;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    /// Included packs ready to use.
    Gallery,
    /// Every pack.
    Library,
    /// The 17 pointers of one.
    Pack,
    Catalogue,
    History,
    Concept,
    Settings,
}

/// Included packs that share the same family name.
#[derive(Clone, Debug)]
pub(crate) struct Family {
    pub name: String,
    pub style: Style,
    /// Indices into `collection.packs()`.
    pub variants: Vec<usize>,
    /// Index inside `self.variants` currently shown on the card.
    pub chosen: usize,
}

/// An included pack opened to inspect or try before saving it in the library.
pub(crate) struct IncludedPreview {
    pub included: Included,
    pub card: Installed,
}

/// The pictures of an included pack, made away from the window.
#[derive(Debug)]
pub struct PreparedPreview {
    card: Installed,
    /// The pack of the library with these same pointers.
    saved: Option<PathBuf>,
    pictures: BTreeMap<Role, Picture>,
    appearance: (u32, Backdrop, bool),
}

/// An included pack beside the library, waiting for its turn to be used.
#[derive(Debug)]
pub struct PreparedWear {
    pack: PreparedPack,
    faces: Vec<Handle>,
}

/// The pictures of the gallery, made while the application opens.
#[derive(Debug, Default)]
pub struct PreparedPictures(Vec<(String, art::Faces)>);

/// The packs that come with the program. Their pictures begin to be read as soon as it is made.
pub struct Gallery {
    collection: Collection,
    families: Vec<Family>,
    pictures: Receiver<PreparedPictures>,
}

impl From<Collection> for Gallery {
    fn from(collection: Collection) -> Self {
        let mut families: Vec<Family> = Vec::new();
        for (i, pack) in collection.packs().iter().enumerate() {
            if let Some(family) = families.iter_mut().find(|f| f.name == pack.family) {
                family.variants.push(i);
            } else {
                families.push(Family {
                    name: pack.family.clone(),
                    style: pack.style,
                    variants: vec![i],
                    chosen: 0,
                });
            }
        }
        // Only the first variant of each family; the others are read on demand.
        let first: Vec<Included> = families
            .iter()
            .map(|family| collection.packs()[family.variants[0]].clone())
            .collect();
        let packs = collection.clone();
        let pictures = aside(move || {
            let faces = together(&first, |pack| {
                let faces = art::decode_faces(&packs.picture(pack).ok()?)?;
                Some((pack.id.clone(), faces))
            });
            PreparedPictures(faces.into_iter().flatten().collect())
        });
        Self {
            collection,
            families,
            pictures,
        }
    }
}

/// Messages are cloned, and this can only be taken once.
type Prepared<T> = std::result::Result<Arc<Mutex<Option<T>>>, String>;

/// The four arrows of the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Left,
    Right,
    Up,
    Down,
}

/// What can be taken back from a notice.
#[derive(Clone, Debug)]
pub(crate) enum Back {
    Change(u64),
    Removed(PathBuf),
    Details {
        saved: Box<Installed>,
        before: PackDetails,
    },
    /// The mixture that was made, the one that it took the place of, and the pack that was chosen.
    Mixed {
        made: Option<Box<Installed>>,
        before: Option<PathBuf>,
        was: PathBuf,
    },
}

#[derive(Clone, Debug)]
pub(crate) struct Notice {
    pub words: String,
    pub bad: bool,
    pub back: Option<Back>,
}

#[derive(Clone, Debug)]
pub enum Message {
    PickFile,
    PickFolder,
    Bring(Option<PathBuf>),
    Brought(std::result::Result<Vec<PathBuf>, String>),
    Hover(bool),
    /// The side bar, with its words or only its signs.
    Fold,
    Select(usize),
    Go(Page),
    Backdrop(Backdrop),
    Side(u32),
    Hotspot(bool),
    Language(Lang),
    Theme(Surface),
    Accent(Accent),
    /// Whether the desktop is light.
    Daylight(bool),
    Trying(bool),
    /// The pointer that a place of the rehearsal asks for.
    Zone(Role),
    /// The hand is no longer over that place.
    Left(Role),
    Moved(Option<Point>),
    /// The hand is over a pointer of the pack, or it went away.
    Over(Role, bool),
    Front(bool),
    Wear,
    CursorSize(u32),
    #[cfg(windows)]
    MouseAccessibility,
    Undo(u64),
    KeepConflicts(u64, BTreeSet<String>),
    /// Goes on without the records that cannot be read.
    LeaveBlocked,
    GoBefore(u64),
    Home,
    Quiet,
    /// Takes back what the notice tells.
    Back,
    Remove,
    /// One pointer of the chosen pack, or the whole of it.
    Role(Option<Role>),
    /// The chosen pointer, taken from another pack.
    Swap(usize),
    Search(String),
    /// What is looked for in the gallery of included packs.
    GalleryWanted(String),
    GalleryStyle(Option<Style>),
    GalleryVariant(usize, usize),
    GalleryWear(usize),
    GalleryReady(u64, Prepared<PreparedWear>),
    GalleryPreview(usize),
    GalleryPreviewReady(u64, Prepared<PreparedPreview>),
    GalleryPictures(Arc<PreparedPictures>),
    /// Included packs that were found in the library, by their identifier and folder.
    Recognised(Vec<(String, PathBuf)>),
    /// What is looked for in the catalogue.
    Wanted(String),
    Style(Option<Style>),
    Ready(bool),
    Find,
    Tab(bool),
    Escape,
    Enter,
    Step(Way),
    Wide(f32),
    Open(String),
    CopyLicences,
    ConceptRole(Role),
    ConceptColour(&'static str, &'static str),
    ConceptBorder(f32),
    ConceptShadow(f32),
    ConceptSave,
    ConceptKeep,
    EditDetails,
    DetailsInput(usize, String),
    SaveDetails,
    CancelDetails,
    ConceptSaveIn(Option<PathBuf>),
}

/// What the user chose, kept for the next time.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Taste {
    lang: Lang,
    #[serde(default)]
    surface: Surface,
    #[serde(default)]
    accent: Accent,
    #[serde(default)]
    folded: bool,
}

/// Below this width there is no room for the words of the side bar.
pub(crate) const PACK_NAME: &str = "pack-detail-name";
const NARROW: f32 = 1080.0;

/// How a desktop wears a pack: the state that it needs. The flag lets it install files first.
pub type Outfit = Box<dyn Fn(&Installed, bool) -> Result<State>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    Now,
    Outside,
    NextSession,
    Never(Why),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Variable,
    Desktop,
}

impl Reach {
    pub(crate) fn can_wear(self) -> bool {
        !matches!(self, Self::Never(_))
    }

    pub(crate) fn refusal(self, l: Lang) -> Option<(&'static str, &'static str)> {
        match self {
            Self::Never(Why::Variable) => Some((
                l.t(
                    "Tu sesión fija los cursores con XCURSOR_THEME.",
                    "Your session sets the pointers with XCURSOR_THEME.",
                ),
                l.t(
                    "Quita esa línea de su configuración y vuelve a entrar.",
                    "Remove that line from its settings and log in again.",
                ),
            )),
            Self::Never(Why::Desktop) => Some((
                l.t(
                    "Este escritorio no deja cambiar los cursores desde aquí.",
                    "This desktop does not let them be changed from here.",
                ),
                l.t(
                    "Puedes mirarlos y probarlos.",
                    "You can still look at them and try them.",
                ),
            )),
            _ => None,
        }
    }

    pub(crate) fn delay(self, l: Lang) -> Option<&'static str> {
        match self {
            Self::Outside => Some(l.t(
                "En esta ventana lo verás cuando vuelvas a abrirla.",
                "You will see it in this window when you open it again.",
            )),
            Self::NextSession => Some(l.t(
                "Lo verás en todo cuando cierres sesión y vuelvas a entrar.",
                "You will see it everywhere after you log out and back in.",
            )),
            _ => None,
        }
    }
}

pub struct App {
    outfit: Outfit,
    theme_setting: Option<String>,
    pub(crate) reach: Reach,
    real: bool,
    pub(crate) lang: Lang,
    pub(crate) surface: Surface,
    pub(crate) accent: Accent,
    pub(crate) look: Look,
    daylight: bool,
    folded: bool,
    /// The words of the side bar were asked for in a narrow window. It is not kept.
    peek: bool,
    /// Our own drawings, for the places that would be empty.
    pub(crate) company: BTreeMap<Role, Handle>,
    taste: PathBuf,
    pub(crate) trying: bool,
    pub(crate) zone: Role,
    pub(crate) place: Option<Point>,
    library: Library,
    root: PathBuf,
    history: History,
    system: Box<dyn PointerSystem>,
    pub(crate) packs: Vec<Installed>,
    pub(crate) faces: Vec<Vec<Handle>>,
    pub(crate) selected: Option<usize>,
    pub(crate) details: Option<(Installed, [String; 3])>,
    pub(crate) shown: BTreeMap<Role, Picture>,
    pub(crate) worn: Option<PathBuf>,
    pub(crate) worn_arrow: Option<Handle>,
    home: Option<(State, State)>,
    pub(crate) changes: Vec<Change>,
    pub(crate) cursor_size: Option<(String, Option<String>)>,
    pub(crate) quarantined: Vec<PathBuf>,
    pub(crate) blocked: bool,
    pub(crate) page: Page,
    pub(crate) backdrop: Backdrop,
    pub(crate) side: u32,
    pub(crate) hotspot: bool,
    pub(crate) hover: bool,
    pub(crate) busy: bool,
    /// Changes to have the whole window drawn again. See [`App::theme`].
    fresh: bool,
    over: Option<Role>,
    /// Behind other windows nobody looks, and nothing moves.
    front: bool,
    pub(crate) notice: Option<Notice>,
    pub(crate) role: Option<Role>,
    /// The chosen pointer as it is in every pack, by the place of the pack.
    pub(crate) alike: BTreeMap<(usize, Role), Handle>,
    pub(crate) search: String,
    collection: Collection,
    pub(crate) families: Vec<Family>,
    pub(crate) gallery_pictures: BTreeMap<String, art::Faces>,
    coming: Option<Receiver<PreparedPictures>>,
    pub(crate) gallery_wanted: String,
    pub(crate) gallery_style: Option<Style>,
    pub(crate) from_gallery: bool,
    preview: Option<IncludedPreview>,
    putting: Option<(Included, bool)>,
    wear_request: u64,
    opening: Option<Included>,
    preview_request: u64,
    /// The included packs that are in the library, by their identifier, and the file that remembers them.
    included_folders: BTreeMap<String, PathBuf>,
    recognised: PathBuf,
    /// The packs of the library already compared with an included one, and whether there may be others.
    compared: BTreeSet<(String, PathBuf)>,
    unsettled: bool,
    /// Read once: it does not change while the application is open.
    known: Vec<Known>,
    pub(crate) wanted: String,
    pub(crate) style: Option<Style>,
    /// Only the packs whose author gives them ready for Windows.
    pub(crate) ready: bool,
    wide: f32,
    pub(crate) concept: Concept,
    pub(crate) concept_shown: Option<Picture>,
}

impl App {
    /// `root` is the folder of Punterola. Everything that it keeps is there.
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
                accent: Accent::default(),
                folded: false,
            });
        let daylight = daylight().unwrap_or(false);
        let mut app = Self {
            outfit: Box::new(|pack, install| {
                if install {
                    pack.windows_state()
                } else {
                    pack.windows_state_for_lookup()
                }
            }),
            theme_setting: None,
            real,
            reach: if real {
                Reach::Now
            } else {
                Reach::Never(Why::Desktop)
            },
            lang: kept.lang,
            surface: kept.surface,
            accent: kept.accent,
            look: Look::of(kept.surface, kept.accent, daylight),
            daylight,
            folded: kept.folded,
            peek: false,
            company: BTreeMap::new(),
            taste,
            trying: false,
            zone: Role::Arrow,
            place: None,
            library: Library::open(root.join("packs"))?,
            root: root.join("packs"),
            history: History::open(root.join("history"))?,
            system,
            packs: Vec::new(),
            faces: Vec::new(),
            selected: None,
            details: None,
            shown: BTreeMap::new(),
            worn: None,
            worn_arrow: None,
            home: None,
            changes: Vec::new(),
            cursor_size: None,
            quarantined: Vec::new(),
            blocked: false,
            page: Page::Library,
            backdrop: Backdrop::Dark,
            side: 48,
            hotspot: false,
            hover: false,
            busy: false,
            fresh: false,
            over: None,
            front: true,
            notice: None,
            role: None,
            alike: BTreeMap::new(),
            search: String::new(),
            collection: Collection::default(),
            families: Vec::new(),
            gallery_pictures: BTreeMap::new(),
            coming: None,
            gallery_wanted: String::new(),
            gallery_style: None,
            from_gallery: false,
            preview: None,
            putting: None,
            wear_request: 0,
            opening: None,
            preview_request: 0,
            included_folders: BTreeMap::new(),
            recognised: root.join("included.json"),
            compared: BTreeSet::new(),
            unsettled: false,
            known: catalogue::all().unwrap_or_default(),
            wanted: String::new(),
            style: None,
            ready: false,
            wide: 1240.0,
            concept: Concept::sample(Role::Arrow),
            concept_shown: None,
        };
        app.dress();
        app.reload();
        let worn = app
            .packs
            .iter()
            .position(|p| Some(&p.folder) == app.worn.as_ref());
        app.select(worn.or((!app.packs.is_empty()).then_some(0)));
        Ok(app)
    }

    pub fn reaching(mut self, reach: Reach) -> Self {
        self.reach = reach;
        self
    }

    /// Limits gallery restoration to the current desktop when other desktops share the journal.
    pub fn with_theme_setting(mut self, setting: String) -> Self {
        self.theme_setting = Some(setting);
        self
    }

    /// How to wear a pack on desktops that use themes instead of individual pointers.
    pub fn dressed_by(mut self, outfit: Outfit) -> Self {
        self.outfit = outfit;
        self.reload();
        let worn = self.worn.clone();
        self.open_folder(worn.as_deref());
        self
    }

    /// Adds the packs that come with the program. Without any, the application starts in the library as before.
    pub fn with_collection(mut self, gallery: impl Into<Gallery>) -> Self {
        let gallery = gallery.into();
        self.collection = gallery.collection;
        self.recognise_included();
        self.families = gallery.families;
        self.gallery_pictures.clear();
        self.coming = Some(gallery.pictures);
        if !self.families.is_empty() {
            // Pre-select the variant that is already in use, if any.
            for family in &mut self.families {
                if let Some(pos) = family.variants.iter().position(|&idx| {
                    let inc = &self.collection.packs()[idx];
                    self.included_folders
                        .get(&inc.id)
                        .is_some_and(|folder| Some(folder) == self.worn.as_ref())
                }) {
                    family.chosen = pos;
                }
            }
            self.page = Page::Gallery;
        }
        self
    }

    /// Hangs the pictures of the gallery. They are nearly always ready by now, and the window opens with them. Otherwise
    /// it opens with their room, and they come all at once.
    pub fn begin(&mut self) -> Task<Message> {
        let Some(mut coming) = self.coming.take() else {
            return Task::none();
        };
        match coming.try_recv() {
            Ok(None) => Task::perform(coming, |pictures| {
                Message::GalleryPictures(Arc::new(pictures.unwrap_or_default()))
            }),
            ready => {
                self.hang(&ready.ok().flatten().unwrap_or_default());
                Task::none()
            }
        }
    }

    fn hang(&mut self, pictures: &PreparedPictures) {
        for (id, faces) in &pictures.0 {
            self.gallery_pictures
                .entry(id.clone())
                .or_insert_with(|| faces.clone());
        }
        // The pack in use may be another variant, and the other thread may not have worked.
        let visible: Vec<usize> = self
            .families
            .iter()
            .filter_map(|f| f.variants.get(f.chosen).copied())
            .collect();
        for index in visible {
            self.ensure_gallery_picture(index);
        }
    }

    /// Finds the included packs that are already in the library by what was noted the last time. The others are compared
    /// later, away from the window.
    fn recognise_included(&mut self) {
        let kept = notes(&self.recognised);
        self.included_folders = self
            .collection
            .packs()
            .iter()
            .filter_map(|inc| {
                let name = kept.get(&inc.sha256)?;
                let pack = self.packs.iter().find(|pack| {
                    pack.folder.file_name().is_some_and(|f| f == name.as_str())
                        && included_metadata(pack, inc)
                })?;
                Some((inc.id.clone(), pack.folder.clone()))
            })
            .collect();
        self.unsettled = true;
    }

    fn alike(&self, inc: &Included) -> Vec<Installed> {
        self.packs
            .iter()
            .filter(|pack| included_metadata(pack, inc))
            .cloned()
            .collect()
    }

    /// A card can be the same with other pointers inside, so the packs that are new in the library are compared with the
    /// archive, once each.
    fn compare_included(&mut self) -> Option<Task<Message>> {
        if !std::mem::take(&mut self.unsettled) {
            return None;
        }
        let mut wanted = Vec::new();
        for inc in self.collection.packs() {
            if self.included_installed_index(inc).is_some() {
                continue;
            }
            let mut alike = self.alike(inc);
            alike.retain(|pack| {
                !self
                    .compared
                    .contains(&(inc.id.clone(), pack.folder.clone()))
            });
            if !alike.is_empty() {
                wanted.push((inc.clone(), alike));
            }
        }
        if wanted.is_empty() {
            return None;
        }
        for (inc, alike) in &wanted {
            let asked = alike.iter().map(|p| (inc.id.clone(), p.folder.clone()));
            self.compared.extend(asked);
        }
        let (collection, root, path) = (
            self.collection.clone(),
            self.root.clone(),
            self.recognised.clone(),
        );
        let found = aside(move || -> Vec<(String, PathBuf)> {
            let found: Vec<(Included, PathBuf)> = wanted
                .into_iter()
                .filter_map(|(inc, alike)| {
                    let folder = same_contents(&collection.pack(&inc).ok()?, &alike)?;
                    Some((inc, folder))
                })
                .collect();
            for (inc, folder) in &found {
                note(&root, &path, inc, Some(folder));
            }
            found.into_iter().map(|(inc, f)| (inc.id, f)).collect()
        });
        Some(Task::perform(found, |found| {
            Message::Recognised(found.unwrap_or_default())
        }))
    }

    fn recognised(&mut self, found: Vec<(String, PathBuf)>) {
        for (id, folder) in found {
            let worn = Some(&folder) == self.worn.as_ref();
            self.included_folders.insert(id.clone(), folder);
            // The card shows the variant in use, as when the application opens.
            let packs = self.collection.packs();
            let place = self.families.iter().enumerate().find_map(|(at, family)| {
                let variant = family.variants.iter().position(|&i| packs[i].id == id)?;
                Some((at, variant))
            });
            if let Some((family, variant)) = place.filter(|_| worn) {
                self.families[family].chosen = variant;
                self.ensure_gallery_picture(self.families[family].variants[variant]);
            }
        }
    }

    pub(crate) fn has_collection(&self) -> bool {
        !self.families.is_empty()
    }

    pub(crate) fn included(&self, index: usize) -> Option<&Included> {
        self.collection.packs().get(index)
    }

    pub(crate) fn previewing(&self) -> Option<&IncludedPreview> {
        self.preview.as_ref().filter(|_| self.page == Page::Pack)
    }

    pub(crate) fn included_installed_index(&self, inc: &Included) -> Option<usize> {
        let folder = self.included_folders.get(&inc.id)?;
        self.packs
            .iter()
            .position(|p| &p.folder == folder && included_metadata(p, inc))
    }

    pub(crate) fn is_included_worn(&self, inc: &Included) -> bool {
        self.included_installed_index(inc)
            .is_some_and(|index| Some(&self.packs[index].folder) == self.worn.as_ref())
    }

    /// Indices of families matching the gallery search and style filter.
    pub(crate) fn gallery_found(&self) -> Vec<usize> {
        let wanted = self.gallery_wanted.trim().to_lowercase();
        let has = |v: &str| v.to_lowercase().contains(&wanted);
        (0..self.families.len())
            .filter(|&i| {
                let family = &self.families[i];
                self.gallery_style.is_none_or(|s| s == family.style)
                    && (wanted.is_empty()
                        || has(&family.name)
                        || family.variants.iter().any(|&idx| {
                            self.collection
                                .packs()
                                .get(idx)
                                .is_some_and(|p| has(&p.variant) || has(&p.author))
                        }))
            })
            .collect()
    }

    fn ensure_gallery_picture(&mut self, index: usize) {
        let Some(pack) = self.collection.packs().get(index) else {
            return;
        };
        if self.gallery_pictures.contains_key(&pack.id) {
            return;
        }
        if let Ok(bytes) = self.collection.picture(pack)
            && let Some(faces) = art::decode_faces(&bytes)
        {
            self.gallery_pictures.insert(pack.id.clone(), faces);
        }
    }

    /// Iced only draws again what changed, and with the screen at 125 or 150 % it leaves the edges of the words that were there.
    /// It draws everything when the background is another one, so it gets one that differs in less than what a pixel can tell.
    pub fn lang(&self) -> Lang {
        self.lang
    }

    pub fn theme(&self) -> Theme {
        self.look.theme(self.fresh)
    }

    /// The colours, and our drawings with them.
    fn dress(&mut self) {
        self.look = Look::of(self.surface, self.accent, self.daylight);
        let main = self.accent.colour(true);
        let pale = look::mix(main, iced::Color::WHITE, 0.5);
        self.company = [Role::Arrow, Role::Hand, Role::Help, Role::Wait]
            .into_iter()
            .filter_map(|role| {
                let concept = Concept {
                    fill: [pale.to_string(), main.to_string()],
                    border: "#1D1A27".into(),
                    ..Concept::sample(role)
                };
                Some((role, picture::still(&concept.draw_still(&[96]).ok()?, 96)?))
            })
            .collect();
    }

    fn narrow(&self) -> bool {
        self.wide < NARROW
    }
    /// Whether the side bar shows only its signs.
    pub(crate) fn compact(&self) -> bool {
        if self.narrow() {
            !self.peek
        } else {
            self.folded
        }
    }
    /// How many tiles of at least this width fit in the middle.
    pub(crate) fn columns(&self, tile: f32, gap: f32) -> usize {
        let side = if self.compact() {
            view::SLIM
        } else {
            view::SIDE_BAR
        };
        let right = if self.inspects() {
            view::INSPECTOR + 10.0
        } else {
            0.0
        };
        // The gaps of the window, the margins of the page and its scroll bar.
        let room = self.wide - side - right - 30.0 - 2.0 * view::MARGIN - 12.0;
        ((room + gap) / (tile + gap)).floor().max(1.0) as usize
    }
    /// Whether the panel on the right has something to tell.
    pub(crate) fn inspects(&self) -> bool {
        self.chosen().is_some()
            && match self.page {
                Page::Library => !self.seen().is_empty(),
                Page::Pack => true,
                _ => false,
            }
    }

    /// The packs of the catalogue that pass the filters.
    pub(crate) fn found(&self) -> Vec<&Known> {
        let wanted = self.wanted.trim().to_lowercase();
        let has = |v: &str| v.to_lowercase().contains(&wanted);
        self.known
            .iter()
            .filter(|k| {
                !self
                    .collection
                    .packs()
                    .iter()
                    .any(|p| p.page.eq_ignore_ascii_case(&k.page))
            })
            .filter(|k| self.style.is_none_or(|s| s == k.style))
            .filter(|k| !self.ready || k.windows)
            .filter(|k| has(&k.name) || has(&k.author) || k.license.as_deref().is_some_and(has))
            .collect()
    }
    /// The known pack that a name seems to belong to, as `catalogue::by_name` but without reading it again.
    pub(crate) fn resembles(&self, name: &str) -> Option<&Known> {
        let name = name.to_lowercase();
        self.known
            .iter()
            .find(|k| k.begins.iter().any(|b| name.starts_with(&b.to_lowercase())))
    }

    fn tell(&mut self, words: impl Into<String>, bad: bool, back: Option<Back>) {
        self.notice = Some(Notice {
            words: words.into(),
            bad,
            back,
        });
    }

    fn fail(&mut self, error: &cursor_core::Error) {
        self.tell(self.lang.error(error), true, None);
    }

    fn included_error(lang: Lang, error: &cursor_core::Error) -> String {
        match error {
            cursor_core::Error::Pack(_) | cursor_core::Error::Io { .. } => lang
                .t(
                    "Este pack incluido está dañado o falta. No se ha cambiado nada.",
                    "This included pack is damaged or missing. Nothing was changed.",
                )
                .to_owned(),
            other => lang.error(other),
        }
    }

    /// Looks again at the packs, the history and what the desktop has now.
    fn reload(&mut self) {
        self.reload_with_faces(None);
    }

    fn reload_with_faces(&mut self, mut prepared: Option<(&Path, Vec<Handle>)>) {
        let chosen = self.chosen().map(|p| p.folder.clone());
        self.unsettled = true;
        match self.library.list() {
            Ok(packs) => {
                let old_packs = std::mem::replace(&mut self.packs, packs);
                let mut old_faces: BTreeMap<_, _> = old_packs
                    .into_iter()
                    .zip(std::mem::take(&mut self.faces))
                    .map(|(pack, faces)| (pack.folder.clone(), (pack, faces)))
                    .collect();
                let kept: Vec<Option<Vec<Handle>>> = self
                    .packs
                    .iter()
                    .map(|pack| {
                        if prepared
                            .as_ref()
                            .is_some_and(|(path, _)| *path == pack.folder)
                        {
                            return prepared.take().map(|(_, faces)| faces);
                        }
                        let (old, faces) = old_faces.remove(&pack.folder)?;
                        (old.files == pack.files).then_some(faces)
                    })
                    .collect();
                let new: Vec<&Installed> = self
                    .packs
                    .iter()
                    .zip(&kept)
                    .filter(|(_, faces)| faces.is_none())
                    .map(|(pack, _)| pack)
                    .collect();
                let mut new = together(&new, |pack| -> Vec<Handle> {
                    [Role::Arrow, Role::Hand, Role::Wait, Role::IBeam]
                        .into_iter()
                        .filter_map(|role| pack.first_moment(role))
                        .filter_map(|p| picture::still(&p, 64))
                        .collect()
                })
                .into_iter();
                self.faces = kept
                    .into_iter()
                    .map(|faces| faces.or_else(|| new.next()).unwrap_or_default())
                    .collect();
            }
            Err(e) => self.fail(&e),
        }
        self.home = None;
        if !self.real {
            self.worn = None;
            self.worn_arrow = None;
            self.selected = chosen.and_then(|f| self.packs.iter().position(|p| p.folder == f));
            return;
        }
        match self.history.inspect(self.system.as_ref()) {
            Ok(report) => {
                self.home = home_of(&report, self.theme_setting.as_deref()).and_then(|home| {
                    let keys: Vec<_> = home.keys().map(String::as_str).collect();
                    let now = self.system.read(&keys).ok().filter(|now| now != &home)?;
                    Some((now, home))
                });
                self.changes = report.changes;
                self.quarantined = report.quarantined;
                self.blocked = report.blocked.is_some();
                if let Some(path) = report.blocked {
                    self.fail(&cursor_core::Error::HistoryBlocked(path));
                }
            }
            Err(e) => self.fail(&e),
        }
        self.cursor_size = self.system.cursor_size();
        // Asked only once: on Linux, every question starts a program.
        let mut now = None;
        self.worn = self
            .packs
            .iter()
            .find(|p| {
                (self.outfit)(p, false).is_ok_and(|state| {
                    let now = now.get_or_insert_with(|| {
                        let names: Vec<&str> = state.keys().map(String::as_str).collect();
                        self.system.read(&names).ok()
                    });
                    now.as_ref()
                        .is_some_and(|current| self.system.matches_pack(p, current, &state))
                })
            })
            .map(|p| p.folder.clone());
        self.worn_arrow = self
            .worn_pack()
            .and_then(|pack| pack.first_moment(Role::Arrow))
            .and_then(|pointer| picture::still(&pointer, 24));
        // The list is by name, so the chosen one may have moved.
        self.selected = chosen.and_then(|f| self.packs.iter().position(|p| p.folder == f));
    }

    pub(crate) fn worn_pack(&self) -> Option<&Installed> {
        self.packs
            .iter()
            .find(|pack| Some(&pack.folder) == self.worn.as_ref())
    }

    pub(crate) fn chosen(&self) -> Option<&Installed> {
        if let Some(preview) = self.previewing() {
            return Some(&preview.card);
        }
        self.selected.and_then(|i| self.packs.get(i))
    }

    /// The packs that the search lets see, by their place.
    pub(crate) fn seen(&self) -> Vec<usize> {
        let wanted = self.search.trim().to_lowercase();
        let has = |v: &Option<String>| {
            v.as_ref()
                .is_some_and(|v| v.to_lowercase().contains(&wanted))
        };
        (0..self.packs.len())
            .filter(|i| {
                let info = &self.packs[*i].info;
                info.name.to_lowercase().contains(&wanted)
                    || has(&info.author)
                    || has(&info.license)
            })
            .collect()
    }

    fn open_folder(&mut self, folder: Option<&Path>) {
        let index = self
            .packs
            .iter()
            .position(|p| Some(p.folder.as_path()) == folder);
        self.select(index.or((!self.packs.is_empty()).then_some(0)));
    }

    fn select(&mut self, index: Option<usize>) {
        self.preview = None;
        self.details = None;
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
        // What only moves a picture is drawn alone. Anything else may change words, and they need a clean window.
        self.fresh ^= !matches!(message, Message::Moved(_) | Message::Over(..));
        if let Message::GalleryPictures(pictures) = &message {
            self.hang(pictures);
            return Task::none();
        }
        let previous = self.page;
        let task = self.act(message);
        if self.page != previous {
            self.opening = None;
            self.putting = None;
            if previous == Page::Pack && self.preview.is_some() {
                self.leave_preview();
            }
            if self.page == Page::Gallery {
                self.reload();
            }
        }
        match self.compare_included() {
            Some(compare) => Task::batch([task, compare]),
            None => task,
        }
    }

    /// The only pointer that moves: the one under the hand, or else the chosen one. The rest stay still, which is calmer
    /// and leaves the processor alone.
    fn moving(&self) -> Option<Role> {
        match self.page {
            Page::Pack if self.trying => self.place.map(|_| {
                if self.shown.contains_key(&self.zone) {
                    self.zone
                } else {
                    Role::Arrow
                }
            }),
            Page::Pack => self.over.or(self.role),
            Page::Concept => Some(self.concept.role),
            _ => None,
        }
    }
    fn act(&mut self, message: Message) -> Task<Message> {
        if matches!(
            message,
            Message::Undo(_)
                | Message::GoBefore(_)
                | Message::KeepConflicts(..)
                | Message::CursorSize(_)
                | Message::Back
                | Message::Home
        ) {
            self.putting = None;
            self.opening = None;
        }
        if !self.real
            && matches!(
                message,
                Message::CursorSize(_)
                    | Message::Undo(_)
                    | Message::KeepConflicts(..)
                    | Message::LeaveBlocked
                    | Message::GoBefore(_)
                    | Message::Home
            )
        {
            return Task::none();
        }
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
                        self.opening = None;
                        self.putting = None;
                        self.leave_preview();
                        self.reload();
                        self.page = Page::Library;
                        let first = self.packs.iter().position(|p| folders.contains(&p.folder));
                        self.select(first);
                        let text = if folders.len() == 1 {
                            self.lang.t("Pack añadido.", "Pack added.").to_owned()
                        } else {
                            self.lang.plural_n(
                                folders.len() as u64,
                                ("{n} pack añadido.", "{n} pack added."),
                                ("{n} packs añadidos.", "{n} packs added."),
                                "{n} packs added. [few]",
                                "{n} packs added.",
                            )
                        };
                        self.tell(text, false, None);
                    }
                    Err(text) => self.tell(text, true, None),
                }
            }
            Message::Hover(on) => self.hover = on,
            // The first time chooses and the second one opens.
            Message::Select(index)
                if self.selected == Some(index) && self.page == Page::Library =>
            {
                self.page = Page::Pack
            }
            Message::Select(index) => {
                self.preview = None;
                self.from_gallery = false;
                self.select(Some(index));
            }
            Message::Theme(surface) => {
                self.surface = surface;
                self.dress();
                self.remember();
            }
            Message::Accent(accent) => {
                self.accent = accent;
                self.dress();
                self.remember();
            }
            Message::Daylight(on) => self.dawn(on),
            Message::Fold if self.narrow() => self.peek = !self.peek,
            Message::Fold => {
                self.folded = !self.folded;
                self.remember();
            }
            Message::Trying(on) => (self.trying, self.zone, self.place) = (on, Role::Arrow, None),
            Message::Zone(role) => self.zone = role,
            // The next place may have spoken before the one that is left.
            Message::Left(role) if self.zone == role => self.zone = Role::Arrow,
            Message::Left(_) => {}
            Message::Moved(place) => self.place = place,
            Message::Over(role, true) => self.over = Some(role),
            Message::Over(role, false) if self.over == Some(role) => self.over = None,
            Message::Over(..) => {}
            Message::Go(page) => {
                self.details = None;
                if page != Page::Pack {
                    self.leave_preview();
                }
                (self.page, self.role, self.over) = (page, None, None);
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
            Message::Front(on) => {
                self.front = on;
                // Whoever changed the theme of Windows was in another window, so coming back is the time to look.
                if on && self.page == Page::Gallery {
                    self.reload();
                }
                if let Some(light) = daylight() {
                    self.dawn(light);
                }
            }
            Message::Wear => {
                if let Some(inc) = self.previewing().map(|p| p.included.clone()) {
                    return self.wear_included(inc, false);
                } else {
                    self.wear();
                }
            }
            Message::CursorSize(size) => self.resize_pointer(size),
            #[cfg(windows)]
            Message::MouseAccessibility => {
                if let Err(e) = open::that_detached("ms-settings:easeofaccess-mousepointer") {
                    self.fail(&cursor_core::Error::System(e.to_string()));
                }
            }
            Message::Undo(id) => {
                let result = self.history.undo(self.system.as_mut(), id).map(|()| 1);
                self.went_back(result);
            }
            Message::KeepConflicts(id, roles) => {
                let result = self
                    .history
                    .keep_conflicts(self.system.as_mut(), id, &roles);
                self.went_back(result.map(|()| 1));
            }
            Message::LeaveBlocked => {
                let done = self.history.leave_blocked(self.system.as_ref());
                self.notice = None;
                self.reload();
                if let Err(e) = done {
                    self.fail(&e);
                }
            }
            Message::GoBefore(id) => {
                let result = self.history.go_before(self.system.as_mut(), id);
                self.went_back(result);
            }
            Message::Home => self.restore_home(),
            Message::Quiet => self.notice = None,
            Message::CopyLicences => {
                if self.notice.is_none() {
                    self.tell(
                        self.lang.t("Licencias copiadas.", "Licences copied."),
                        false,
                        None,
                    );
                }
                return iced::clipboard::write(
                    include_str!("../assets/RUST-LICENSES.md").to_owned(),
                );
            }
            Message::Open(page) => {
                // The address may come from a pack, so it can only be a page.
                if page.starts_with("https://")
                    && let Err(e) = open::that_detached(&page)
                {
                    self.tell(e.to_string(), true, None);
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
            Message::ConceptKeep => self.keep_concept(),
            Message::EditDetails => {
                if let Some(pack) = self.chosen().filter(|p| p.made_here()).cloned() {
                    let details = pack.details();
                    self.details = Some((
                        pack,
                        [
                            details.name,
                            details.author.unwrap_or_default(),
                            details.license.unwrap_or_default(),
                        ],
                    ));
                    return iced::widget::operation::focus(PACK_NAME);
                }
            }
            Message::DetailsInput(field, text) => {
                if let Some(value) = self
                    .details
                    .as_mut()
                    .and_then(|(_, draft)| draft.get_mut(field))
                {
                    *value = text;
                }
            }
            Message::SaveDetails => self.save_details(),
            Message::CancelDetails => self.details = None,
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
                Ok(path) => self.tell(
                    self.lang
                        .t("Guardado: {path}", "Saved: {path}")
                        .replace("{path}", &path.display().to_string()),
                    false,
                    None,
                ),
                Err(e) => self.fail(&e),
            },
            Message::Role(role) => self.look_at(role),
            Message::Swap(from) => self.swap(from),
            Message::Remove => self.remove(),
            Message::Back => match self.notice.take().and_then(|n| n.back) {
                Some(Back::Change(id)) => {
                    let result = self.history.undo(self.system.as_mut(), id).map(|()| 1);
                    self.went_back(result);
                }
                Some(Back::Details { saved, before }) => {
                    let done = self
                        .history
                        .edit_library(|| self.library.edit_details(&saved, before));
                    self.reload();
                    self.open_folder(Some(&saved.folder));
                    if let Err(e) = done {
                        self.details_failed(&e);
                    }
                }
                Some(Back::Removed(folder)) => {
                    let done = self.history.edit_library(|| self.library.restore(&folder));
                    self.reload();
                    self.open_folder(Some(&folder));
                    if let Err(e) = done {
                        self.fail(&e);
                    }
                }
                Some(Back::Mixed { made, before, was }) => {
                    let done = self.history.edit_library(|| {
                        self.library.exchange(
                            made.as_ref().map(|p| p.folder.as_path()),
                            before.as_deref(),
                            || {
                                made.as_deref()
                                    .map_or(Ok(false), |pack| self.pack_in_use(pack))
                            },
                        )
                    });
                    self.reload();
                    match done {
                        Ok(()) => self.open_folder(Some(&was)),
                        Err(e) => self.tell(
                            self.lang.error(&e),
                            true,
                            Some(Back::Mixed { made, before, was }),
                        ),
                    }
                }
                None => {}
            },
            Message::Search(words) => {
                self.search = words;
                let seen = self.seen();
                if !self.selected.is_some_and(|i| seen.contains(&i))
                    && let Some(first) = seen.first()
                {
                    self.select(Some(*first));
                }
            }
            Message::GalleryWanted(words) => (self.gallery_wanted, self.opening) = (words, None),
            Message::GalleryStyle(style) => (self.gallery_style, self.opening) = (style, None),
            Message::GalleryVariant(family_idx, variant_pos) => {
                self.opening = None;
                self.putting = None;
                if let Some(family) = self.families.get_mut(family_idx)
                    && variant_pos < family.variants.len()
                {
                    family.chosen = variant_pos;
                    let pack_idx = family.variants[variant_pos];
                    self.ensure_gallery_picture(pack_idx);
                }
            }
            Message::GalleryWear(family_idx) => {
                if let Some(inc) = self
                    .families
                    .get(family_idx)
                    .and_then(|f| f.variants.get(f.chosen))
                    .and_then(|&idx| self.collection.packs().get(idx))
                    .cloned()
                {
                    return self.wear_included(inc, true);
                }
            }
            Message::GalleryReady(request, result) => self.finish_wearing(request, result),
            Message::GalleryPreview(family_idx) => return self.preview_included(family_idx),
            Message::GalleryPreviewReady(request, result) => self.finish_preview(request, result),
            // See `update`: nothing else changes with them.
            Message::GalleryPictures(_) => {}
            Message::Recognised(found) => self.recognised(found),
            Message::Wanted(words) => self.wanted = words,
            Message::Style(style) => self.style = style,
            Message::Ready(on) => self.ready = on,
            Message::Tab(back) => return view::focus::tab(back),
            Message::Find => {
                if !matches!(self.page, Page::Catalogue | Page::Gallery) {
                    (self.page, self.role) = (
                        if self.has_collection() {
                            Page::Gallery
                        } else {
                            Page::Library
                        },
                        None,
                    );
                }
                return view::focus::search();
            }
            Message::Escape => match (self.page, self.role) {
                _ if self.details.is_some() => self.details = None,
                _ if self.notice.is_some() => self.notice = None,
                (Page::Pack, Some(_)) => self.role = None,
                (Page::Pack, None) => {
                    let back = if self.from_gallery {
                        Page::Gallery
                    } else {
                        Page::Library
                    };
                    self.leave_preview();
                    self.page = back;
                }
                (Page::Gallery, _) if !self.gallery_wanted.is_empty() => {
                    (self.gallery_wanted, self.opening) = (String::new(), None)
                }
                (Page::Library, _) => self.search.clear(),
                (Page::Catalogue, _) if !self.wanted.is_empty() => self.wanted.clear(),
                (Page::Concept, _) => self.page = Page::Settings,
                _ => {
                    self.page = if self.has_collection() {
                        Page::Gallery
                    } else {
                        Page::Library
                    }
                }
            },
            Message::Enter if self.page == Page::Library && self.selected.is_some() => {
                self.page = Page::Pack
            }
            Message::Enter => {}
            Message::Step(way) => self.step(way),
            Message::Wide(wide) => {
                let was = self.narrow();
                self.wide = wide;
                self.peek &= was == self.narrow();
            }
        }
        Task::none()
    }

    fn dawn(&mut self, daylight: bool) {
        if self.daylight != daylight {
            self.daylight = daylight;
            self.dress();
        }
    }

    fn remember(&mut self) {
        let taste = Taste {
            lang: self.lang,
            surface: self.surface,
            accent: self.accent,
            folded: self.folded,
        };
        let kept = serde_json::to_vec(&taste)
            .map_err(cursor_core::Error::from)
            .and_then(|d| cursor_core::history::write_whole(&self.taste, &d));
        if let Err(e) = kept {
            self.fail(&e);
        }
    }

    fn keep_concept(&mut self) {
        let name = format!(
            "{} · {}",
            self.lang.t("Mi concepto", "My concept"),
            self.lang.role(self.concept.role)
        );
        let result = self
            .history
            .edit_library(|| self.library.add_concept(&self.concept, name));
        match result {
            Ok(pack) => {
                self.reload();
                self.open_folder(Some(&pack.folder));
                (self.page, self.role) = (Page::Library, None);
                self.search.clear();
                self.tell(
                    self.lang.t(
                        "Concepto en la biblioteca.",
                        "Concept saved to the library.",
                    ),
                    false,
                    None,
                );
            }
            Err(e) => self.fail(&e),
        }
    }

    fn save_details(&mut self) {
        let Some((pack, [name, author, license])) = &self.details else {
            return;
        };
        if name.trim().is_empty() {
            return;
        }
        let optional = |text: &str| (!text.trim().is_empty()).then(|| text.trim().to_owned());
        let details = PackDetails {
            name: name.trim().to_owned(),
            author: optional(author),
            license: optional(license),
        };
        let before = pack.details();
        if details == before {
            self.details = None;
            return;
        }
        let done = self
            .history
            .edit_library(|| self.library.edit_details(pack, details));
        match done {
            Ok(saved) => {
                self.reload();
                self.open_folder(Some(&saved.folder));
                self.tell(
                    self.lang.t("Datos guardados.", "Details saved."),
                    false,
                    Some(Back::Details {
                        saved: Box::new(saved),
                        before,
                    }),
                );
            }
            Err(e) => self.details_failed(&e),
        }
    }

    fn details_failed(&mut self, error: &cursor_core::Error) {
        if matches!(error, cursor_core::Error::Conflict) {
            self.tell(
                self.lang.t(
                    "La ficha ha cambiado. Ábrela de nuevo.",
                    "The pack details changed. Open them again.",
                ),
                true,
                None,
            );
            self.details = None;
            self.reload();
        } else {
            self.fail(error);
        }
    }

    fn resize_pointer(&mut self, size: u32) {
        if !self.reach.can_wear() {
            return;
        }
        let Some((key, current)) = self.cursor_size.as_ref() else {
            return;
        };
        let size_value = size.to_string();
        if current.as_deref() == Some(&size_value) {
            return;
        }
        let name = self.lang.t("Tamaño del cursor", "Pointer size");
        let title = format!("{name} · {size} px");
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let state = State::from([(key.clone(), Value::Text(size_value))]);
        let done = self
            .history
            .apply(self.system.as_mut(), &title, state, time);
        self.reload();
        match done {
            Ok(change) => self.tell(title, false, Some(Back::Change(change.id))),
            Err(e) => self.fail(&e),
        }
    }

    fn wear_included(&mut self, inc: Included, from_gallery: bool) -> Task<Message> {
        if !self.can_wear_now() {
            return Task::none();
        }
        self.opening = None;
        self.putting = Some((inc.clone(), from_gallery));
        self.wear_request += 1;
        let request = self.wear_request;
        let collection = self.collection.clone();
        let root = self.root.clone();
        let lang = self.lang;
        Task::perform(
            async move {
                let pack = collection
                    .pack(&inc)
                    .map_err(|e| Self::included_error(lang, &e))?;
                let prepare = || -> Result<_> {
                    let faces = [Role::Arrow, Role::Hand, Role::Wait, Role::IBeam]
                        .iter()
                        .filter_map(|role| pack.pointers.get(role))
                        .filter_map(|pointer| picture::still(pointer, 64))
                        .collect();
                    let pack = Library::open(root)?.prepare_add(&pack)?;
                    Ok(Arc::new(Mutex::new(Some(PreparedWear { pack, faces }))))
                };
                prepare().map_err(|e| lang.error(&e))
            },
            move |prepared| Message::GalleryReady(request, prepared),
        )
    }

    fn finish_wearing(&mut self, request: u64, prepared: Prepared<PreparedWear>) {
        if request != self.wear_request {
            return;
        }
        let Some((inc, from_gallery)) = self.putting.take() else {
            return;
        };
        let Some(PreparedWear { pack, faces }) = self.take_prepared(prepared) else {
            return;
        };
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_secs();
        let mut saved = None;
        let title = pack.card().info.name.clone();
        let done = self
            .history
            .apply_with(self.system.as_mut(), &title, now, || {
                let installed = self.library.commit_add(pack)?;
                let state = (self.outfit)(&installed, true);
                saved = Some(installed.folder);
                state
            });
        if let Some(folder) = &saved {
            let before = self.included_folders.insert(inc.id.clone(), folder.clone());
            if before.as_ref() != Some(folder) {
                note(&self.root, &self.recognised, &inc, Some(folder));
            }
        }
        self.reload_with_faces(saved.as_deref().map(|folder| (folder, faces)));
        match done {
            Ok(change) => {
                if self.previewing().is_some_and(|p| p.included == inc) {
                    self.preview = None;
                    self.selected = self.included_installed_index(&inc);
                }
                if from_gallery {
                    self.notice = None;
                } else {
                    self.tell(
                        self.lang
                            .t("Ahora llevas {pack}", "You are wearing {pack}")
                            .replace("{pack}", &change.title),
                        false,
                        Some(Back::Change(change.id)),
                    );
                }
            }
            Err(e) => self.fail(&e),
        }
    }

    fn take_prepared<T>(&mut self, prepared: Prepared<T>) -> Option<T> {
        match prepared {
            Ok(data) => data.lock().ok()?.take(),
            Err(words) => {
                self.tell(words, true, None);
                None
            }
        }
    }

    fn preview_included(&mut self, family_idx: usize) -> Task<Message> {
        let Some(inc) = self
            .families
            .get(family_idx)
            .and_then(|f| f.variants.get(f.chosen))
            .and_then(|&idx| self.collection.packs().get(idx))
            .cloned()
        else {
            return Task::none();
        };
        self.putting = None;
        self.opening = Some(inc.clone());
        self.preview_request += 1;
        let request = self.preview_request;
        let collection = self.collection.clone();
        let lang = self.lang;
        let appearance = (self.side, self.backdrop, self.hotspot);
        let alike = self.alike(&inc);
        let known = self.included_folders.get(&inc.id).cloned();
        let (root, path) = (self.root.clone(), self.recognised.clone());
        Task::perform(
            async move {
                let prepare = || -> Result<_> {
                    let pack = collection.pack(&inc)?;
                    // What is seen has to be what is used, whatever the notes say.
                    let saved = same_contents(&pack, &alike);
                    if saved != known {
                        note(&root, &path, &inc, saved.as_deref());
                    }
                    let files: BTreeMap<Role, String> = pack
                        .pointers
                        .iter()
                        .map(|(&role, pointer)| {
                            let ext = if pointer.is_animated() { "ani" } else { "cur" };
                            (role, format!("{}.{ext}", role.name()))
                        })
                        .collect();
                    let card = serde_json::from_value::<Installed>(serde_json::json!({
                        "info": pack.info,
                        "files": files,
                    }))?;
                    let (side, backdrop, hotspot) = appearance;
                    let pictures = pack
                        .pointers
                        .into_iter()
                        .map(|(role, pointer)| {
                            let picture = Picture::new(pointer, side, backdrop, hotspot);
                            picture.prepare();
                            (role, picture)
                        })
                        .collect();
                    Ok(Arc::new(Mutex::new(Some(PreparedPreview {
                        card,
                        saved,
                        pictures,
                        appearance,
                    }))))
                };
                prepare().map_err(|e| Self::included_error(lang, &e))
            },
            move |prepared| Message::GalleryPreviewReady(request, prepared),
        )
    }

    fn finish_preview(&mut self, request: u64, prepared: Prepared<PreparedPreview>) {
        if request != self.preview_request {
            return;
        }
        let Some(included) = self.opening.take() else {
            return;
        };
        let Some(PreparedPreview {
            card,
            saved,
            pictures,
            appearance,
        }) = self.take_prepared(prepared)
        else {
            return;
        };
        self.details = None;
        self.shown = pictures;
        match saved {
            Some(folder) => self.included_folders.insert(included.id.clone(), folder),
            None => self.included_folders.remove(&included.id),
        };
        if let Some(index) = self.included_installed_index(&included) {
            self.selected = Some(index);
            self.preview = None;
        } else {
            self.preview = Some(IncludedPreview { included, card });
        }
        if appearance != (self.side, self.backdrop, self.hotspot) {
            self.paint();
        }
        self.from_gallery = true;
        (self.page, self.role, self.over) = (Page::Pack, None, None);
    }

    fn leave_preview(&mut self) {
        let had_preview = self.preview.take().is_some();
        self.from_gallery = false;
        if had_preview {
            let selected = self.selected;
            self.select(selected);
        }
    }

    fn wear(&mut self) {
        if !self.can_wear_now() {
            return;
        }
        let Some(pack) = self.selected.and_then(|i| self.packs.get(i)) else {
            return;
        };
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_secs();
        let done = self
            .history
            .apply_with(self.system.as_mut(), &pack.info.name, now, || {
                self.library.check_visible(pack)?;
                (self.outfit)(pack, true)
            });
        self.reload();
        match done {
            Ok(change) => self.tell(
                self.lang
                    .t("Ahora llevas {pack}", "You are wearing {pack}")
                    .replace("{pack}", &change.title),
                false,
                Some(Back::Change(change.id)),
            ),
            Err(e) => self.fail(&e),
        }
    }

    fn look_at(&mut self, role: Option<Role>) {
        self.role = role;
        self.alike.clear();
        if let Some(role) = role {
            let pictures = together(&self.packs, |p| picture::still(&p.first_moment(role)?, 48));
            self.alike = (0..)
                .zip(pictures)
                .filter_map(|(i, picture)| Some(((i, role), picture?)))
                .collect();
        }
    }

    /// Out of the list, but not out of the disk: it can be put back, and the history still leads to it.
    fn remove(&mut self) {
        if self.previewing().is_some() {
            return;
        }
        let Some(pack) = self.chosen().cloned() else {
            return;
        };
        let done = self.history.edit_library(|| {
            self.library
                .remove_if_unused(&pack.folder, || self.pack_in_use(&pack))
        });
        if matches!(done, Err(cursor_core::Error::PackInUse)) {
            if self.worn.as_ref() != Some(&pack.folder) {
                self.reload();
                self.fail(&cursor_core::Error::PackInUse);
            }
            return;
        }
        (self.page, self.role) = (Page::Library, None);
        self.reload();
        self.open_folder(None);
        match done {
            Ok(()) => self.tell(
                self.lang
                    .t("Has quitado {pack}", "You took out {pack}")
                    .replace("{pack}", &pack.info.name),
                false,
                Some(Back::Removed(pack.folder)),
            ),
            Err(e) => self.fail(&e),
        }
    }

    fn pack_in_use(&self, pack: &Installed) -> Result<bool> {
        let wanted = (self.outfit)(pack, false)?;
        let names = wanted.keys().map(String::as_str).collect::<Vec<_>>();
        let current = self.system.read(&names)?;
        Ok(self.system.matches_pack(pack, &current, &wanted) || current.values().any(|value| {
            matches!(value, Value::Text(path) if Path::new(path).starts_with(&pack.folder))
        }))
    }

    /// A mixture with this pointer of another pack. Changing a mixture makes a new one that takes its place.
    fn swap(&mut self, from: usize) {
        if self.previewing().is_some() {
            return;
        }
        let (Some(role), Some(base), Some(from)) = (
            self.role,
            self.chosen().cloned(),
            self.packs.get(from).cloned(),
        ) else {
            return;
        };
        let mixture = !base.info.mixed.is_empty();
        let name = if mixture {
            base.info.name.clone()
        } else {
            self.lang.t("Mi mezcla", "My mixture").to_owned()
        };
        let result = self.history.edit_library(|| {
            self.library.check_visible(&base)?;
            self.library.check_visible(&from)?;
            let (made, added) = self.library.mix_for_exchange(&base, role, &from, &name)?;
            let mut before = None;
            if mixture && made.folder != base.folder {
                match self
                    .library
                    .remove_if_unused(&base.folder, || self.pack_in_use(&base))
                {
                    Ok(()) => before = Some(base.folder.clone()),
                    Err(cursor_core::Error::PackInUse) => {}
                    Err(error) => return Err(error),
                }
            }
            Ok((made, added, before))
        });
        let (made, added, before) = match result {
            Ok(result) => result,
            Err(error) => {
                self.reload();
                return self.fail(&error);
            }
        };
        self.reload();
        self.open_folder(Some(&made.folder));
        self.look_at(Some(role));
        let words = self
            .lang
            .t(
                "{role} de {pack} en tu mezcla.",
                "{role} from {pack} in your mixture.",
            )
            .replace("{role}", self.lang.role(role))
            .replace("{pack}", &from.info.credit(role).pack);
        let back = (added || before.is_some()).then_some(Back::Mixed {
            made: added.then(|| Box::new(made)),
            before,
            was: base.folder,
        });
        self.tell(words, false, back);
    }

    /// Moves the choice with the arrows, by the packs or by the pointers of one.
    fn step(&mut self, way: Way) {
        let (count, now, columns) = match self.page {
            Page::Library => {
                let seen = self.seen();
                (
                    seen.len(),
                    self.selected
                        .and_then(|i| seen.iter().position(|s| *s == i)),
                    self.columns(view::PACK, view::GAP),
                )
            }
            Page::Pack if !self.trying => (
                Role::ALL.len(),
                self.role
                    .and_then(|r| Role::ALL.iter().position(|o| *o == r)),
                self.columns(view::POINTER, view::GAP),
            ),
            _ => return,
        };
        let next = match (now, way) {
            (None, _) => 0,
            (Some(i), Way::Left) => i.saturating_sub(1),
            (Some(i), Way::Right) => i + 1,
            (Some(i), Way::Up) => i.checked_sub(columns).unwrap_or(i),
            (Some(i), Way::Down) => i + columns,
        };
        if next >= count {
            return;
        }
        if self.page == Page::Library {
            self.select(self.seen().get(next).copied())
        } else {
            self.look_at(Role::ALL.get(next).copied())
        }
    }

    fn restore_home(&mut self) {
        if !self.real {
            return;
        }
        let Some((now, expected)) = self.home.clone() else {
            return;
        };
        let title = self
            .lang
            .t("Tus cursores de antes", "Your earlier pointers");
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let done =
            self.history
                .apply_from_history(self.system.as_mut(), title, time, &now, |report| {
                    let home = home_of(report, self.theme_setting.as_deref())
                        .ok_or(cursor_core::Error::Conflict)?;
                    if home != expected {
                        return Err(cursor_core::Error::Conflict);
                    }
                    Ok(home)
                });
        self.reload();
        match done {
            Ok(Some((change, missing))) => {
                let words = self.restored(&missing);
                self.tell(words, false, Some(Back::Change(change.id)));
            }
            Ok(None) => {}
            Err(e) => self.fail(&e),
        }
    }

    /// What to say after a restoration, with the pointers whose files are gone.
    fn restored(&self, missing: &BTreeSet<String>) -> String {
        if missing.is_empty() {
            return self
                .lang
                .t(
                    "Los cursores vuelven a estar como antes.",
                    "The pointers are as they were before.",
                )
                .to_owned();
        }
        self.lang
            .t(
                "Se restauraron tus ajustes. Ya no están los archivos de: {roles}",
                "Your settings were restored. The files are missing for: {roles}",
            )
            .replace("{roles}", &self.lang.roles(missing))
    }

    fn went_back(&mut self, result: Result<usize>) {
        let undone = |change: &&Change| change.phase == Phase::Undone;
        let before: BTreeSet<u64> = self.changes.iter().filter(undone).map(|c| c.id).collect();
        self.reload();
        if let Err(e) = result {
            return self.fail(&e);
        }
        // From the newest to the oldest, so that the last word on each pointer is the one that stays.
        let mut lost = BTreeSet::new();
        for change in self.changes.iter().filter(undone) {
            if !before.contains(&change.id) {
                lost.retain(|role| !change.before.contains_key(role));
                lost.extend(change.lost.iter().cloned());
            }
        }
        self.tell(self.restored(&lost), false, None);
    }

    /// The pointer allowed to animate while the window has focus.
    pub fn animating(&self) -> Option<Role> {
        let role = self.moving()?;
        let picture = match self.page {
            Page::Concept => self.concept_shown.as_ref(),
            _ => self.shown.get(&role),
        };
        (self.front && picture.is_some_and(Picture::moves)).then_some(role)
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let drops = event::listen_with(|event, status, _| match event {
            iced::Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if status == event::Status::Ignored =>
            {
                press(&key, modifiers)
            }
            iced::Event::Window(
                window::Event::Opened { size, .. } | window::Event::Resized(size),
            ) => Some(Message::Wide(size.width)),
            iced::Event::Window(window::Event::FileDropped(path)) => {
                Some(Message::Bring(Some(path)))
            }
            iced::Event::Window(window::Event::FileHovered(_)) => Some(Message::Hover(true)),
            iced::Event::Window(window::Event::FilesHoveredLeft) => Some(Message::Hover(false)),
            iced::Event::Window(window::Event::Focused) => Some(Message::Front(true)),
            iced::Event::Window(window::Event::Unfocused) => Some(Message::Front(false)),
            _ => None,
        });
        #[cfg(not(windows))]
        let drops = Subscription::batch([
            drops,
            iced::system::theme_changes()
                .map(|mode| Message::Daylight(mode == iced::theme::Mode::Light)),
        ]);
        drops
    }

    /// The last change that is still in place.
    pub(crate) fn last(&self) -> Option<&Change> {
        self.changes
            .iter()
            .find(|c| c.phase.unfinished())
            .or_else(|| {
                self.changes.iter().find(|c| {
                    c.phase == Phase::Applied
                        && !c.after.keys().any(|key| key.ends_with(":cursor-size"))
                })
            })
    }

    pub(crate) fn putting(&self) -> Option<&Included> {
        self.putting.as_ref().map(|(pack, _)| pack)
    }

    pub(crate) fn can_wear_now(&self) -> bool {
        self.reach.can_wear()
            && !self.blocked
            && self.unfinished().is_none()
            && self.putting.is_none()
    }

    pub(crate) fn unfinished(&self) -> Option<&Change> {
        self.changes.iter().find(|c| c.phase.unfinished())
    }

    pub(crate) fn can_go_home(&self) -> bool {
        self.home.is_some()
    }
}

/// Follow a continuous line of changes for these settings, from the newest one that can be read. A gap could hide
/// a change to the same settings, even if the two visible states on either side happen to match, so it ends the line.
fn home_of(report: &HistoryReport, theme_setting: Option<&str>) -> Option<State> {
    if report.blocked.is_some() || report.changes.iter().any(|c| c.phase.unfinished()) {
        return None;
    }
    let mut previous = report.changes.first()?.id;
    let mut home: Option<&Change> = None;
    for change in &report.changes {
        if change.id != previous {
            break;
        }
        previous = change.id - 1;
        if change.phase == Phase::Undone
            || change.after.keys().all(|key| key.ends_with(":cursor-size"))
        {
            continue;
        }
        if let Some(setting) = theme_setting {
            if !change.after.contains_key(setting) {
                continue;
            }
            if change.after.len() != 1 {
                return None;
            }
        }
        if let Some(newer) = home {
            if !change.after.keys().eq(newer.before.keys()) {
                if change
                    .after
                    .keys()
                    .any(|key| newer.before.contains_key(key))
                {
                    return None;
                }
                continue;
            }
            if newer.before != change.after {
                return Some(newer.before.clone());
            }
        }
        if change.phase != Phase::Applied {
            return None;
        }
        if change.baseline {
            return Some(change.after.clone());
        }
        home = Some(change);
    }
    home.map(|change| change.before.clone())
}

/// Which included packs are in the library: the checksum of the archive and the name of the folder.
fn notes(path: &Path) -> BTreeMap<String, String> {
    cursor_core::read_limited(path, 1024 * 1024)
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default()
}

/// Changes one of the notes and keeps those of the other windows. Without them everything works the same, only slower,
/// so a failure is not worth a word.
fn note(root: &Path, path: &Path, inc: &Included, folder: Option<&Path>) {
    let _ = Library::open(root).and_then(|library| {
        library.locked(|| {
            let before = notes(path);
            let mut kept = before.clone();
            kept.retain(|_, name| root.join(name).is_dir());
            match folder.and_then(Path::file_name).and_then(|f| f.to_str()) {
                Some(name) => kept.insert(inc.sha256.clone(), name.to_owned()),
                None => kept.remove(&inc.sha256),
            };
            if kept == before {
                return Ok(());
            }
            cursor_core::history::write_whole(path, &serde_json::to_vec(&kept)?)
        })
    });
}

fn same_contents(pack: &Pack, among: &[Installed]) -> Option<PathBuf> {
    let same = among.iter().find(|saved| saved.has_contents(pack))?;
    Some(same.folder.clone())
}

fn included_metadata(installed: &Installed, included: &Included) -> bool {
    installed.info.mixed.is_empty()
        && !installed.made_here()
        && installed.info.name == included.name()
        && installed.info.author.as_deref() == Some(included.author.as_str())
        && installed.info.license.as_deref() == Some(included.license.as_str())
        && installed.info.source.as_deref() == Some(included.page.as_str())
}

/// Whether Windows shows its applications in light colours. The window cannot tell it: Iced fixes the theme of its frame,
/// and from then on it no longer hears the changes.
#[cfg(windows)]
fn daylight() -> Option<bool> {
    windows_registry::CURRENT_USER
        .open(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|key| key.get_u32("AppsUseLightTheme"))
        .ok()
        .map(|light| light != 0)
}
#[cfg(not(windows))]
fn daylight() -> Option<bool> {
    None
}

pub(crate) const SEARCH: &str = "search";

/// What the keyboard asks for.
pub fn press(key: &keyboard::Key, modifiers: keyboard::Modifiers) -> Option<Message> {
    use keyboard::key::Named;
    match key.as_ref() {
        keyboard::Key::Character("f") if modifiers.command() => Some(Message::Find),
        keyboard::Key::Character("b") if modifiers.command() => Some(Message::Fold),
        keyboard::Key::Character("o" | "O") if modifiers.command() && modifiers.shift() => {
            Some(Message::PickFolder)
        }
        keyboard::Key::Character("o") if modifiers.command() => Some(Message::PickFile),
        keyboard::Key::Named(named) => match named {
            Named::Tab if !modifiers.command() && !modifiers.alt() => {
                Some(Message::Tab(modifiers.shift()))
            }
            Named::Escape => Some(Message::Escape),
            Named::Enter => Some(Message::Enter),
            Named::ArrowLeft => Some(Message::Step(Way::Left)),
            Named::ArrowRight => Some(Message::Step(Way::Right)),
            Named::ArrowUp => Some(Message::Step(Way::Up)),
            Named::ArrowDown => Some(Message::Step(Way::Down)),
            _ => None,
        },
        _ => None,
    }
}

/// Does something long on a thread of its own, which begins now. Iced has a single one for every task, and there the packs
/// that are asked for would wait. Without room for a thread, there is no answer.
fn aside<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Receiver<T> {
    let (say, answer) = oneshot::channel();
    let _ = std::thread::Builder::new().spawn(move || say.send(work()));
    answer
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

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn looking_again_only_draws_the_packs_that_are_new() {
        let temp = tempfile::tempdir().unwrap();
        let system = cursor_core::system::MemorySystem::default();
        let mut app = App::new(temp.path(), Box::new(system), true, Lang::Es).unwrap();
        let add = |role| {
            let library = Library::open(temp.path().join("packs")).unwrap();
            library
                .add_concept(&Concept::sample(role), role.name().into())
                .unwrap()
        };
        let known = |app: &App, pack: &Installed| {
            let at = app.packs.iter().position(|p| p.folder == pack.folder);
            app.faces[at.unwrap()][0].id()
        };
        let hand = add(Role::Hand);
        app.reload();
        let before = known(&app, &hand);
        // This one goes first in the list.
        let arrow = add(Role::Arrow);
        app.reload();
        assert_eq!(app.packs.len(), 2);
        assert_eq!(known(&app, &hand), before);
        assert_ne!(known(&app, &arrow), before);
    }
}
