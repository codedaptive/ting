use super::sync_run::SyncRun;
use ::store::StoreError;
use crate::index::DetectionContext;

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
            let mut files: Vec<String> = run.store.all_files()?.into_iter().map(|file| file.path).collect();
            files.extend_from_slice(added);
            files.sort();
            files.dedup();
            files
        }
    };
    if run.cancelled() {
        return Ok(None);
    }
    Ok(Some(DetectionContext::new(run.root, &files).framework_names()))
}
