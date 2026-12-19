//! `sync_framework_names`: the frameworks one sync extracts its files with.

use super::sync_run::SyncRun;
use ::store::StoreError;
use crate::index::DetectionContext;

/// The fork's sync detection (`4fdda779`, `src/extraction/index.ts`:2424,4054-4058): `None`, no detection, when the
/// sync extracts no file or is cancelled. Otherwise `Some` of the names detection finds, possibly none; it runs over
/// `scanned`, whole-tree discovery's paths, or for a sync of named paths over the paths the store holds after this
/// sync's removals plus `added`, sorted and each once.
pub(super) fn sync_framework_names(
    run: &SyncRun,
    scanned: Option<Vec<String>>,
    added: &[String],
    extracting: bool,
) -> Result<Option<Vec<String>>, StoreError> {
    if !extracting || run.cancelled() {
        return Ok(None);
    }
    let files = match scanned {
        Some(files) => files,
        None => {
            let mut files = run.store.file_paths()?;
            files.extend_from_slice(added);
            files.sort();
            files.dedup();
            files
        }
    };
    Ok(Some(DetectionContext::new(run.root, &files).framework_names()))
}
