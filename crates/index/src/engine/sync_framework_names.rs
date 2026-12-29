use super::sync_run::SyncRun;
use ::shared::git::default_vcs;
use ::store::StoreError;
use crate::index::{with_framework_view, DetectionContext};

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
    Ok(Some(with_framework_view(
        &default_vcs(),
        run.root,
        run.options.commit_tree,
        &files,
        |view| DetectionContext::new(view.folder, &files, view.files).framework_names(),
    )))
}
