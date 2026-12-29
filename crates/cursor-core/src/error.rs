use std::path::PathBuf;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The bytes do not make a pointer. The text says which rule they break.
    #[error("invalid pointer file: {0}")]
    Invalid(&'static str),
    #[error("the hotspot ({x}, {y}) is outside of the {width}x{height} image")]
    Hotspot {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },
    #[error("{0} is over the limit")]
    TooLarge(&'static str),
    #[error("invalid pack: {0}")]
    Pack(String),
    #[error("invalid preset: {0}")]
    Preset(&'static str),
    /// Somebody else changed the pointers. They are left as they are.
    #[error("the pointers changed since then; nothing was touched")]
    Conflict,
    #[error("restoration needs review for these settings: {}", .0.join(", "))]
    RestoreConflict(Vec<String>),
    #[error("restoration finished with external settings preserved: {}", .0.join(", "))]
    PartlyRestored(Vec<String>),
    #[error("a history record may contain an unfinished operation: {}", .0.display())]
    HistoryBlocked(PathBuf),
    #[error("missing cursor resource: {}", .0.display())]
    MissingResource(PathBuf),
    #[error("the pack is currently in use")]
    PackInUse,
    #[error("there is no change number {0} to undo")]
    NoChange(u64),
    /// The desktop refused, and it was put back as it was.
    #[error("the desktop refused the change: {0}")]
    System(String),
    /// The desktop refused, and it also refused to go back.
    #[error("the change failed ({cause}) and could not be taken back ({repair})")]
    Broken { cause: String, repair: String },
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("PNG: {0}")]
    PngRead(#[from] png::DecodingError),
    #[error("PNG: {0}")]
    PngWrite(#[from] png::EncodingError),
    #[error("JSON: {0}")]
    Json(#[from] serde_json::Error),
}

impl Error {
    pub(crate) fn io(path: impl Into<PathBuf>) -> impl FnOnce(std::io::Error) -> Self {
        let path = path.into();
        move |source| Self::Io { path, source }
    }
}
