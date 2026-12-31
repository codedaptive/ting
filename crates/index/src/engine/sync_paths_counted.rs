use std::cell::{LazyCell, OnceCell};
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::path_judgment::PathJudgment;
use super::sync_paths_judged_counted::sync_paths_judged_counted;
use super::ScopeVerdict;
use ::repo_state::{has_no_chain, held_in_folder, HeldVerdict};
use ::source_files::build_scope_ignore;
use ::source_files::DiskFileSource;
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
    let vcs = ::shared::git::default_vcs();
    let vcs = options.git.unwrap_or(&vcs);
    let held = LazyCell::new(|| held_in_folder(vcs, root));
    let no_chain = LazyCell::new(|| has_no_chain(vcs, root).unwrap_or(false));
    let judge = |path: &str, has_record: bool| match (*held)(path) {
        HeldVerdict::Unknown => None,
        HeldVerdict::NotHeld if options.files.is_none() => Some(if *no_chain && has_record {
            PathJudgment::InScope(false)
        } else {
            PathJudgment::LeftAlone
        }),
        HeldVerdict::Held | HeldVerdict::NotHeld => {
            let files = options.files.unwrap_or(&DiskFileSource);
            let scope = scope.unwrap_or_else(|| built.get_or_init(|| build_scope_ignore(root, &scan, None)));
            let verdict = ScopeVerdict::of(files, path, root, Some(&scan.overrides), scope);
            Some(PathJudgment::InScope(verdict == ScopeVerdict::InScope))
        }
    };
    sync_paths_judged_counted(root, store, changes, options, &judge, search, progress, cancel)
}
