//! `index_repo`: the cold build of one repository root into the store.

use std::path::Path;
use std::sync::atomic::AtomicBool;

use crate::index_repo_with::index_repo_with;
use crate::index_seams::IndexSeams;
use index_time::epoch_ms;
use index_types::{IndexOptions, IndexResult};
use index_data::IndexProgress;
use index_git::scope_digest;
use search_sink_api::SearchSink;
use store_handle::Store;
use ::store_kit::StoreError;

/// The fork's `indexAll`: discovers the in-scope files under `root`, sorts them, and detects frameworks once
/// before extraction (`4fdda779`, `src/extraction/index.ts`:2505-2515). Each worker rebuilds its resolvers from
/// those names (`index.ts`:2618-2622), extracts with `extract_one`, and hands the bundles over through
/// the store's writer in sorted path order, `files_per_batch` files per transaction, while later files are still
/// being extracted (`run_watched_pool`, on the system clock). Each file has the fork's parse budget from when a
/// worker takes it, `IndexSeams::default`'s: `parse_budget` of its size on disk in bytes where the fork counts the JS
/// string length (10 s, plus 10 s per whole 100,000, at most 20 s: `src/extraction/parse-pool.ts`:73-75, 140-143), or
/// of 0 bytes when it cannot be read. A file with no result after `ABANDON_MULTIPLIER` (3, parse-pool.ts:87)
/// budgets is not waited for: it is recorded with its text, no nodes and a `parse_error` "Parse timed out after
/// Nms" (`timed_out_bundle`) and counted errored, and its worker's late result is dropped (fork `onHardTimeout`
/// and `recordParseFailure`, `src/extraction/parse-pool.ts`:507-520, `index.ts`:2725-2738). The fork's retry pass
/// for timed-out files is not run. Then, unless `options.resolve` is off, resolves the stored references over the store
/// (`resolve_scoped_step`) and, when resolution ran, synthesizes callback edges over the resolved graph
/// (`synthesize_store`, `synthesis_step`), setting `SYNTHESIS_PENDING_KEY` to `"0"` when that succeeded. A build
/// deletes no graph row it did not write (resolution deletes only the reference rows it resolved). The segment
/// vocabulary depends on what the store held at the start (fork `src/index.ts`:681, 715-722, 858-865): a store with
/// no nodes is fresh, and its vocabulary is cleared and refilled by the node writes; over an existing graph (or one
/// whose counts cannot be read) the vocabulary is kept, and a build that succeeded prunes the names no node carries any
/// more. `progress` is called on this thread: initially and per accepted file in discovery's loop, per file
/// handed over, per file that finished while an earlier one is still awaited, once for a file past its budget, per
/// batch written, before and after resolution, before synthesis and, when it succeeded, after it (`Linking`); and
/// a pulse once per file the search rebuild reads, before resolution, and, while the build waits for the rebuild, once
/// per wake from the sidecar's progress (`rebuild_with_progress`); a pulse is a report of the current phase with
/// current and total 0 and no file.
/// `cancel` stops after the file being handed over, and the files being extracted stop at their next check point
/// (one handed over after that is recorded `Failed` with a `kernel_cancelled` error; results not handed over are
/// dropped): what was written stays written, resolution does not run, and the result says `cancelled`. An absent scan uses
/// zero-config settings here; only project entry points load `ccting.json`.
///
/// Around the writes: with `options.git`, the git state is begun before discovery; whether the store is fresh is read
/// before the git state is begun. `INDEX_STATE_KEY` is set to "indexing" right after the git state is begun, and a
/// fresh store's vocabulary is cleared after it. After resolution and synthesis, a successful build over an existing
/// graph prunes the vocabulary (`Store::prune_name_segment_vocab`). Cancelled or not, `search` is rebuilt from every
/// node the store holds after extraction, on a scoped thread, from nodes read first, beside resolution, synthesis and
/// the prune; its stamp, `Store::content_revision`, is taken after them; a sidecar failure is a warning in the result.
/// A build that succeeded finishes its job after that stamp, as its last store write, in one
/// `Store::finish_index_job_removing` stamped with the same `indexed_at` its rows got (`finish_index_build`, server
/// spec rules 52 and 56): the module-config snapshot; the frameworks (`stamp_indexed_frameworks`), reusing the
/// post-scan detection only when the store's files are the scanned paths and the files that detection probed are
/// unchanged, and detecting again over the store's files otherwise (`stamp_frameworks`); with `options.git`, the git state as a full
/// write (`finish_git_index_state`); the scope digest (`SCOPE_DIGEST_KEY`): `options.scope_digest`, or with
/// `options.git` the one `scope_digest` reads here before discovery; with at least one file indexed,
/// `INDEXED_WITH_VERSION_KEY` and `INDEXED_WITH_EXTRACTION_VERSION_KEY` (`stamp_index_build`); and `INDEX_STATE_KEY`, how the build ended
/// (`stamp_index_state`). That write raises the write count and clears the incomplete mark. A build that did not
/// succeed is not finished: an incomplete mark its caller set (`Store::with_cold_build`) stays, and only
/// `INDEX_STATE_KEY` is written, with how it ended. A build that returns an error before then leaves "indexing".
///
/// Errors: a store write during extraction that fails ends the build with that error; a file's own failure never
/// does. A store error during resolution does not: the extraction's rows stand, the result's `resolution` is
/// `ResolutionOutcome::Failed` and `success` is false. A synthesis failure, or a failure to clear the pending flag
/// after it, is a warning in the result, never an error or `success = false`. A failed finish write ends the build
/// with its error. A failed `INDEX_STATE_KEY` write on a build that did not succeed, vocabulary clear or prune is
/// ignored: it is neither an error nor a warning, and `success` stays as it was.
pub fn index_repo(
    root: &Path,
    store: &Store,
    options: &IndexOptions,
    search: &mut (dyn SearchSink + Send),
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<IndexResult, StoreError> {
    let indexed_at = options.indexed_at.unwrap_or_else(|| epoch_ms(std::time::SystemTime::now()));
    let scope_digest = options.scope_digest.clone().or_else(|| options.git.map(|vcs| scope_digest(vcs, root)));
    let options = IndexOptions { indexed_at: Some(indexed_at), scope_digest, ..options.clone() };
    index_repo_with(root, store, &options, search, progress, cancel, IndexSeams::default())
}
