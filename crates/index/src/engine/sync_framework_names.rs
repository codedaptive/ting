use super::sync_framework_names_with::sync_framework_names_with;
use super::sync_frameworks::SyncFrameworks;
use super::sync_run::SyncRun;
use ::shared::git::default_vcs;
use ::store::StoreError;

pub(super) fn sync_framework_names(
    run: &SyncRun,
    scanned: Option<Vec<String>>,
    added: &[String],
    extracting: bool,
) -> Result<SyncFrameworks, StoreError> {
    sync_framework_names_with(&default_vcs(), run, scanned, added, extracting)
}
