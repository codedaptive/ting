//! `sync_repo`: bring the index of a repository root in step with the whole tree on disk.

use std::path::Path;
use std::sync::atomic::AtomicBool;

use crate::sync_repo_counted::sync_repo_counted;
use store_handle::Store;
use ::store_kit::StoreError;
use index_types::IndexOptions;
use index_data::IndexProgress;
use search_sink_api::SearchSink;
use index_sync::SyncResult;

/// The fork's `sync` without named paths: a whole-tree reconcile against disk, never against git. Discovery lists
/// the files to index (`scan_directory_with_options` with `options.scan`) and tallies the code and data files passed
/// over and the ignored paths, which the finish of an owned sync writes (`not_indexed_pairs`, server spec rule 46),
/// removing the retired ignored-path count when that finish is marked; then the sync's
/// incomplete mark is opened (`JobMark`, server spec rule 56; set at once on an index that is not complete, unless
/// `job_step`). Under it, an empty segment vocabulary is filled from the graph's names
/// (`Store::heal_segment_vocab_if_empty_before`, the mark set right before its first row and never when it writes
/// nothing; this heal is also `sync_paths`' for the syncs it routes here), before the sync's own node writes would make
/// it non-empty; a failed mark is returned, any other heal error dropped. Then wiped zero-node rows are healed under
/// it, the mark set before the first delete, before loading tracked records with `all_files` (`4fdda779`,
/// `src/extraction/index.ts`:3885-3894). Healing runs even when already cancelled. Every discovered or tracked path is
/// classified: added, modified, removed or unchanged. A regular file with matching size and nonzero whole-ms mtime
/// skips reading; otherwise a matching hash refreshes a changed stat. A tracked grammar-load failure or cancelled
/// extraction (`never_parsed`) bypasses both shortcuts and is re-extracted even when its bytes match.
/// Removed files' rows are deleted, added and modified files are extracted again and their rows replaced; unless
/// `options.resolve` is off, the changed files' pending references are resolved, then after that pass ran, edges and
/// parked references under changed definition names are reopened (`rebind_step`) and every reference still pending
/// is resolved (`sweep_step`), and when synthesis is pending (marked before `run_sync`'s first write, or by a removed,
/// changed or reopened file synthesis read or wrote) it is rerun (`refresh_step`); search receives changed files after
/// the store's commits (see `run_sync`).
/// An absent scan uses zero-config settings here; only project entry points load `ccting.json`.
/// A sync that owns its job (`IndexOptions::job_step` off) with `options.git` and no `options.scope_digest` first reads
/// the scope digest (`scope_digest`, server spec rule 11), before its walk reads scope, and its finish records it.
///
/// `options` are a cold build's: threads, window, `files_per_batch`, `indexed_at` (the clock read once when
/// `None`), resolve, `resolve_batch`, git. `progress` is called on this thread, `cancel` stops after the file being
/// handed over, and the files being extracted at their next check point (one handed over after that is recorded
/// `Failed` with `kernel_cancelled`), as in `index_repo`. Errors: a store read or write before resolution, or while
/// reopening references or rerunning synthesis after it, that fails ends the sync with that error; a file's own failure
/// never does; a store error during resolution is `ResolutionOutcome::Failed` in the result, with `success` false.
pub fn sync_repo(
    root: &Path,
    store: &Store,
    options: &IndexOptions,
    search: &mut dyn SearchSink,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, StoreError> {
    sync_repo_counted(root, store, options, search, progress, cancel).map(|(result, _)| result)
}
