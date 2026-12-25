use std::cell::OnceCell;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::sync_paths_judged_counted::sync_paths_judged_counted;
use super::ScopeVerdict;
use ::source_files::build_scope_ignore;
use ::source_files::ScopeIgnore;
use ::store::Store;
use ::store::StoreError;
use ::watcher::ChangeSet;
use crate::IndexOptions;
use crate::IndexProgress;
use ::search::SearchSink;
use crate::SyncResult;

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_paths_counted(
    root: &Path,
    store: &Store,
    changes: &ChangeSet,
    options: &IndexOptions,
    scope: Option<&ScopeIgnore>,
    search: &mut dyn SearchSink,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<(SyncResult, Option<[(&'static str, String); 3]>), StoreError> {
    let scan = options.scan.clone().unwrap_or_default();
    let built = OnceCell::new();
    let in_scope = |path: &str| {
        let scope = scope.unwrap_or_else(|| built.get_or_init(|| build_scope_ignore(root, &scan, None)));
        ScopeVerdict::of(path, root, Some(&scan.overrides), scope) == ScopeVerdict::InScope
    };
    sync_paths_judged_counted(root, store, changes, options, &in_scope, search, progress, cancel)
}
