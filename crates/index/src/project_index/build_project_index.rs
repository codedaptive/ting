use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::build_project_index_seamed::build_project_index_seamed;
use super::ProjectIndexError;
use crate::index::IndexSeams;
use crate::{IndexOptions, IndexProgress, IndexResult};

pub fn build_project_index(
    root: &Path,
    db_path: &Path,
    options: &IndexOptions<'_>,
    store_busy_timeout: Duration,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<IndexResult, ProjectIndexError> {
    build_project_index_seamed(
        root,
        db_path,
        options,
        store_busy_timeout,
        progress,
        cancel,
        IndexSeams::default(),
    )
}
