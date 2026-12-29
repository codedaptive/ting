use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::overlay_error::OverlayError;
use crate::project_index::sync_project_with_store_counted;
use crate::{IndexOptions, IndexProgress, SyncResult};
use ::repo_state::{with_head_left_out_view, Vcs, VcsError};
use ::search::search::corpus::SearchWriter;
use ::source_files::ScopeIgnore;
use ::store::Store;
use ::watcher::ChangeSet;

#[allow(clippy::too_many_arguments)]
pub(super) fn sync_layer_paths(
    vcs: &dyn Vcs,
    committed: &BTreeSet<String>,
    root: &Path,
    handle: &Store,
    changes: &ChangeSet,
    options: &IndexOptions,
    scope: &ScopeIgnore,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<(SyncResult, Option<SearchWriter>), OverlayError> {
    let mut search = None;
    let named: Vec<String> = changes.changed.iter().chain(&changes.removed)
        .filter(|p| committed.contains(*p)).cloned().collect();
    let (result, _) = with_head_left_out_view(vcs, root, &named, |files| {
        sync_project_with_store_counted(
            root,
            handle,
            &mut search,
            changes,
            &IndexOptions { files: Some(files), ..options.clone() },
            Some(scope),
            progress,
            cancel,
        )
    })
    .map_err(|unread| OverlayError::Vcs(VcsError::Failed(unread.to_string().into())))?
    .map_err(|error| OverlayError::Store(error.error))?;
    Ok((result, search))
}
