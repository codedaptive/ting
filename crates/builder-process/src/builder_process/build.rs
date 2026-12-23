use ::index::{IndexOptions, IndexProgress, IndexResult, ProjectIndexError};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

pub(super) type Build = fn(
    &Path,
    &Path,
    &IndexOptions<'_>,
    Duration,
    &mut dyn FnMut(&IndexProgress),
    Option<&AtomicBool>,
) -> Result<IndexResult, ProjectIndexError>;
