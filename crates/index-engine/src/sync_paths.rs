//! `sync_paths`: bring the index in step with the files one change set names.

use std::path::Path;
use std::sync::atomic::AtomicBool;

use crate::sync_paths_counted::sync_paths_counted;
use ::source_model::ScopeIgnore;
use store_handle::Store;
use ::store_kit::StoreError;
use watcher_bursts::ChangeSet;
use index_types::IndexOptions;
use index_data::IndexProgress;
use search_sink_api::SearchSink;
use index_sync::SyncResult;

/// The fork's `sync` with scoped paths (the watcher's fast path): the paths `changes` names, added, changed and
/// removed alike (the watcher's lists are hints; disk and the store decide), are reconciled with the same per-path
/// steps as `sync_repo`, without a discovery walk. A path counts as present only when it exists and discovery would
/// keep it (the effective scan's overrides and the scope matcher), so a path the project has just excluded leaves
/// the index as a whole-tree sync would remove it. A regular file whose size and nonzero whole-ms mtime match its
/// record skips reading; otherwise a matching hash refreshes a changed stat. Grammar-load failures bypass both
/// shortcuts and are re-extracted even when their bytes match. Named-path sync never heals wiped zero-node file
/// rows. An absent scan uses zero-config settings here, never a config file load.
///
/// After the routing below and the opening of its mark, a named-path sync fills an empty segment vocabulary from the
/// graph's names (`Store::heal_segment_vocab_if_empty_before`, which needs the index lock every caller holds) under
/// that mark: the heal sets the mark right before its first vocabulary row and never when it writes nothing (a routed
/// sync is healed the same way by `sync_repo`). It still runs before the sync's own node writes: those add vocabulary
/// rows, so a heal after them would find it non-empty and skip the unchanged names (the fork captures emptiness
/// before its writes and backfills after, src/index.ts:1205-1212, :1852-1860). A failed mark is returned; any other
/// heal error is dropped, as the heal is advisory. With `job_step` it calls `IndexOptions::step_begin` there, if given,
/// and marks nothing. Names this sync deletes keep their rows until the next full index's prune, as the fork's
/// incremental syncs leave them. A heal moves `Store::revision` only when it writes a vocabulary row, and never
/// `Store::content_revision`, the search sidecar's stamp: a vocabulary row is not content. A sync whose heal set its
/// mark sends `search` a batch stamped at the content revision even with no file to send (`run_sync`); one whose mark
/// is not set sends none, and the sidecar's stamp still matches, since the heal moved no content revision.
///
/// A supplied `scope` judges named paths without another `build_scope_ignore` and its `git ls-files` pass.
/// `FileWatcher::scope` supplies the watcher's current matcher; the caller must keep it coherent with the effective
/// scan, including any injected watcher settings. No watcher source is propagated into `options` here. `None`
/// builds the matcher from the effective scan. Scope-file changes rebuild the watcher's matcher and request a
/// full rescan, which never reads the supplied `scope`.
///
/// A change set with `full_rescan` does not describe the change fully, so it runs `sync_repo` instead. So does a sync
/// that owns its job (`IndexOptions::job_step` off) over an index whose own completion is not complete
/// (`Store::own_completion`, the top layer's on an overlay handle, never the stack's: `IndexCompletion::Incomplete`, a
/// job cut short, or `IndexCompletion::Unrecorded`, no job ever finished): only a whole-tree sync may finish that index
/// as complete (server spec rule 56). A complete layer over an incomplete base syncs its named paths. The other
/// arguments and the errors are `sync_repo`'s, plus a failed read of the completion. A routed sync is whole-tree, so
/// with `options.git` its git state is a full write; only a named-path sync writes it partially. Its walk's
/// not-indexed counts are written as `sync_repo`'s (server spec rule 46); a named-path sync leaves the stored counts.
/// A named-path sync opens its incomplete mark (`JobMark`, server spec rule 56) after that routing: on its complete
/// index it stays unset until the sync's first row write (its vocabulary heal's included), and with `job_step` it is
/// never set (`step_begin`, if given, is called there).
#[allow(clippy::too_many_arguments)] // sync_repo's six plus the change set and the matcher: no natural grouping.
pub fn sync_paths(
    root: &Path,
    store: &Store,
    changes: &ChangeSet,
    options: &IndexOptions,
    scope: Option<&ScopeIgnore>,
    search: &mut dyn SearchSink,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, StoreError> {
    sync_paths_counted(root, store, changes, options, scope, search, progress, cancel).map(|(result, _)| result)
}
