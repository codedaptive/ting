//! Reconcile the indexed rows with a whole tree or a named set of paths.
//!
//! The fork's `sync` after its walk: with `options.git`, the git state is begun (a full one when `scope.full`);
//! the candidates are classified (`reconcile`); unless cancelled, stats for matching hashes are refreshed
//! (`refresh_stats`) before removed files leave the index (`remove_files`). Unless cancelled, with files to
//! extract, framework detection uses discovery's paths or the remaining stored paths plus additions
//! (`sync_framework_names`; fork `4fdda779`, `src/extraction/index.ts`:2424,4054-4058). Added and modified files
//! are extracted again (`reextract`), each write one transaction that deletes the old rows and writes the new ones;
//! then a sync that detected records its frameworks against the last full index's (`follow_sync_frameworks`).
//! Edges into a removed or replaced file from another file this sync removes or extracts again are dropped: their
//! source nodes go in this sync (a file a cancelled sync did not reach keeps its old rows without those edges, and
//! its unchanged record makes the next sync covering it extract it again).
//!
//! Unless cancelled or `options.resolve` is off, the languages whose module configs moved are reopened
//! (`module_config_step`, fork `src/index.ts`:1324-1345). Resolution, unless off, then has three steps. The first pass
//! resolves only the added and modified files' pending references (`resolve_scoped_step`, :1378-1396; a sync that
//! only removed or reopened tries none). After a first pass that ran, other files' edges into nodes of the names
//! whose definitions changed (`definition_delta`, from the removed, added and modified files' (file, name) pairs
//! sampled before removal and after extraction) and the parked references under them are reopened (`rebind_step`,
//! :1634-1656). Then every reference still pending is resolved (`sweep_step`, :1733-1777). As in a cold build,
//! resolved rows are deleted and failures parked. A sync that wrote, removed and reopened nothing does not resolve
//! (`NOTHING_CHANGED`). A store error during resolution is `ResolutionOutcome::Failed` and makes `success` false;
//! the rows the sync wrote stand. A store error while reopening is returned. A successful sync with resolution on
//! that finishes (even one that resolved nothing) stamps the snapshot in its finish, with the configs
//! resolution read (`module_config_stamp_step`, :1027-1033, :1875).
//!
//! Synthesis is marked pending (`SYNTHESIS_PENDING_KEY` = `"1"`, `open_synthesis`) before `run_sync` writes anything
//! but an incomplete mark, git state included, when `sync_synthesis_due` (always on an overlay, whose synthesis checks
//! err toward due; else a flag left set, or references pending; :1226-1228), else before the first removed,
//! re-extracted or reopened file that makes it due (:1240-1245, :1723-1726), after extraction when a definition a
//! changed file now holds under a name in `definition_delta` is a JSX child candidate or a name a const alias may name
//! (`delta_opens_synthesis`, :1259-1266; checked on a cancelled sync too, since the files it wrote stand and the flag
//! left set makes the next sync that resolves run the refresh), or on a moved module config. After the sweep, a sync
//! that resolved reruns synthesis when the flag is set (`refresh_step` with `refresh_synthesis`, :1824-1834); its store
//! error is returned and leaves the flag set.
//!
//! A sync that owns its job (`IndexOptions::job_step` off) sets the incomplete mark once (`JobMark`, server spec rule
//! 56). Its caller opens the mark (`sync_repo_counted`, `sync_paths_counted`), which sets it at once on an index that
//! is not complete, and both set it right before their first healed vocabulary row, `sync_repo_counted` also before its
//! first healed zero-node row is deleted. Here it is set right before the first row write: before the stat refresh when
//! there are stats to refresh, before the removals when there are files to remove, before the re-extraction when there
//! are files to extract and the sync is not cancelled, or before `module_config_step`'s first reopen write. A job step
//! sets none: at the first of those points it calls its caller's `step_begin` hook (`IndexOptions::step_begin`), once.
//! A git start that leaves the stored commit or dirty set to clear (`GitIndexSnapshot::clear`) writes nothing then: the
//! clear goes into the finish, so a sync cut short leaves its mark and the commit its last finished job recorded
//! (server spec rules 55 and 56). A sync that finishes a job cut short or never finished (`JobMark::resumes`) does not trust that stored
//! commit's dirty set for a partial git start. Synthesis pending and a partial git start (the stamp kept) leave the
//! index at its last finished state when the sync stops right after them, so they set no mark.
//!
//! A successful sync that set the mark then finishes (`finish_sync`): the repair of a killed full index's `indexing`
//! state and the walk's not-indexed counts (`SyncScope::not_indexed`) on a whole-tree sync, the git state (with the
//! failed paths as retries) and, with resolution on, the module-config snapshot, in one
//! `Store::finish_index_job_removing` that raises the write count, clears the mark and, with the counts, removes the
//! retired ignored-path count. A sync that is a step of its caller's job writes the git state and the
//! snapshot as advisory metadata and leaves the index-state repair and the counts to its caller's finish
//! (`fold_stamp`, on a fold that reconciled the whole tree). A successful owned sync that set no mark wrote no row
//! on a complete index: of the same pairs, with a git clear still owed, it writes those whose stored value differs in
//! one write that sets no mark and leaves the count, and moves `Store::revision` only when any pair differs or the
//! copied-in mark is set (it clears that mark alone). A failed or cancelled sync finishes nothing and its mark stays.
//!
//! After the sync's row writes and before the finish, a sync that finishes a job cut short or never finished (`JobMark::resumes`) and
//! succeeds has `search` rebuilt from the store and stamped (`rebuild_search`) in place of the batch, since the job it
//! finishes may have written rows whose batch was never sent and this sync finds those files unchanged. Any other
//! sync gives `search` the batch (`notify_search`): a replace per file written, a remove per file removed, and the
//! stamp of `Store::content_revision`, sent even with no file when the sync succeeded and set its mark, since its row
//! writes may have moved the content revision with no file to send. A sync that set no mark wrote no content row, and
//! a failed or cancelled one finishes nothing: neither sends a batch without a file (a sidecar whose stamp then lags
//! is rebuilt at the next open, `check_search`). The finish writes metadata only, so the stamp still matches after it;
//! the finish follows the batch or rebuild, so the index reads incomplete until the sidecar holds the sync's rows. A
//! batch or rebuild that fails is a warning in the result and never holds the finish back. A refresh-only sync that is
//! a step of its caller's job sends a stamp-only batch only when it succeeded and its caller's `step_begin` hook set
//! its mark; a stat refresh moves no content revision, so the sidecar's stamp matches either way.

mod close_index_state;
mod finish_sync;
mod follow_detected_frameworks;
mod follow_sync_frameworks;
mod job_mark;
mod module_config_stamp_step;
mod owned_index_state;
mod run_sync;
mod sync_framework_names;
mod sync_paths;
mod sync_paths_counted;
mod sync_repo;
mod sync_repo_counted;
mod sync_scope;

pub use close_index_state::close_index_state;
pub use sync_paths::sync_paths;
pub use sync_paths_counted::sync_paths_counted;
pub use sync_repo::sync_repo;
