use crate::StoreError;
use shared::PROGRAM_NAME;
use std::fmt;
impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Graph(error) => error.fmt(f),
            StoreError::Kit(err) => write!(f, "index database: {err}"),
            StoreError::Row(err) => write!(f, "index row: {err}"),
            StoreError::Wsl(err) => write!(f, "{err}"),
            StoreError::NoIndex { path } => write!(f, "no index at {}", path.display()),
            StoreError::InvalidPath { path } => {
                write!(f, "index path is not valid UTF-8: {}", path.display())
            }
            StoreError::Unreadable { path, reason } => {
                write!(f, "cannot read the index at {}: {reason}", path.display())
            }
            StoreError::SchemaVersion { found: 0, expected } => write!(
                f,
                "index format version 0; this Ting reads version {expected} \
                 (0: no store version could be read: not a Ting index, or unreadable)"
            ),
            StoreError::SchemaVersion { found, expected } if 0 < *found && found < expected => write!(
                f,
                "index format version {found}; this Ting reads version {expected}; \
                 run `{PROGRAM_NAME} sync` to upgrade the index"
            ),
            StoreError::SchemaVersion { found, expected } => {
                write!(f, "index format version {found}; this Ting reads version {expected}")
            }
            StoreError::ReadOnly => write!(f, "the index was opened for reading; writes need the builder"),
            StoreError::OverlayNeedsBase { path } => {
                write!(f, "the index at {} is an overlay; it opens only over its base", path.display())
            }
            StoreError::StaleLayer { layer, pinned: Some(pinned), base } => write!(
                f,
                "the overlay at {} is pinned to base content revision {pinned}, but its base is at {base}; \
                 rebuild the overlay",
                layer.path().display()
            ),
            StoreError::StaleLayer { layer, pinned: None, base } => write!(
                f,
                "the overlay at {} is not pinned to a base content revision (its base is at {base}); \
                 rebuild the overlay",
                layer.path().display()
            ),
            StoreError::NotAnOverlay { path } => write!(f, "the index at {} is not an overlay", path.display()),
            StoreError::LayerExists { path } => {
                write!(f, "a file already exists at {}; an overlay is created only at a new path", path.display())
            }
            StoreError::PinBySetMetadata => write!(
                f,
                "the overlay's base pin is set by `create`, `write_batch_pinned` or `write_batch_with_metadata`; `set_metadata` does not write it"
            ),
            StoreError::ReservedMetadataKey { key } => {
                write!(f, "the metadata key `{key}` has its own writer; a removal list cannot name it")
            }
            StoreError::MetadataSetAndRemoved { key } => {
                write!(f, "the metadata key `{key}` is named both to set and to remove")
            }
        }
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            StoreError::Graph(error) => Some(error),
            StoreError::Kit(err) => Some(err),
            StoreError::Row(err) => Some(err),
            StoreError::Wsl(err) => Some(err),
            _ => None,
        }
    }
}
