use super::sync_frameworks::SyncFrameworks;
use super::sync_run::SyncRun;
use crate::index::{run_frameworks, DetectionContext};
use ::shared::git::Vcs;
use ::store::StoreError;

pub(super) fn sync_framework_names_with<V: Vcs + Sync>(
    vcs: &V,
    run: &SyncRun,
    scanned: Option<Vec<String>>,
    added: &[String],
    extracting: bool,
) -> Result<SyncFrameworks, StoreError> {
    if !extracting || run.cancelled() {
        return Ok(SyncFrameworks::NotDetected);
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
    let (names, recorded) = run_frameworks(
        vcs,
        run.store,
        run.root,
        run.options.commit_tree,
        &files,
        |view| {
            let (names, unread) = DetectionContext::new(view.folder, &files, view.files).framework_names();
            (!unread).then_some(names)
        },
        std::convert::identity,
    )?;
    Ok(if recorded {
        SyncFrameworks::Recorded(names)
    } else {
        SyncFrameworks::Detected(names)
    })
}
