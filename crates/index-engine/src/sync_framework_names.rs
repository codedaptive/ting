//! `sync_framework_names`: the frameworks one sync extracts its files with.

use index_sync::SyncRun;
use graph_api::FileReads;
use graph_data::GraphError;
use index_frameworks::DetectionContext;

/// The fork's sync detection (`4fdda779`, `src/extraction/index.ts`:2424,4054-4058): `None`, no detection, when the
/// sync extracts no file or is cancelled. Otherwise `Some` of the names detection finds, possibly none; it runs over
/// `scanned`, whole-tree discovery's paths, or for a sync of named paths over the paths the store holds after this
/// sync's removals plus `added`, sorted and each once.
pub(super) fn sync_framework_names(
    run: &SyncRun<'_, impl FileReads>,
    scanned: Option<Vec<String>>,
    added: &[String],
    extracting: bool,
) -> Result<Option<Vec<String>>, GraphError> {
    if !extracting || run.cancelled() {
        return Ok(None);
    }
    let files = match scanned {
        Some(files) => files,
        None => {
            let mut files: Vec<String> = run.store.all_files()?.into_iter().map(|file| file.path).collect();
            files.extend_from_slice(added);
            files.sort();
            files.dedup();
            files
        }
    };
    Ok(Some(DetectionContext::new(run.root, &files).framework_names()))
}
