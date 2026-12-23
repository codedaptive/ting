use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

use super::build_project_index_seamed::build_project_index_seamed;
use super::ProjectIndexError;
use crate::index::IndexSeams;
use crate::{IndexOptions, IndexProgress, IndexResult};

pub fn build_project_index_with_memory(
    root: &Path,
    db_path: &Path,
    options: &IndexOptions<'_>,
    store_busy_timeout: Duration,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
    memory: u64,
) -> Result<IndexResult, ProjectIndexError> {
    build_project_index_seamed(
        root,
        db_path,
        options,
        store_busy_timeout,
        progress,
        cancel,
        IndexSeams { memory: Arc::new(move || memory), ..IndexSeams::default() },
    )
}
