//! `sync_repo_counted`: `sync_repo`, with the not-indexed counts of its whole-tree walk.

use std::cell::Cell;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use super::heal_zero_node_rows::heal_zero_node_rows;
use super::job_mark::JobMark;
use super::never_parsed::never_parsed;
use super::scope_digest::scope_digest;
use ::repo_state::engine::merge_candidates::merge_candidates;
use super::run_sync::run_sync;
use super::sync_run::SyncRun;
use super::sync_scope::SyncScope;
use ::source_files::{scan_directory_with_options, ScanSkipStats, SourceStat};
use ::store::Store;
use ::store::StoreError;
use crate::not_indexed_pairs;
use crate::now_ms;
use crate::IndexOptions;
use crate::IndexProgress;
use ::search::SearchSink;
use crate::SyncResult;

/// `sync_repo`, which has the full contract, also handing back the not-indexed counts its discovery tallied
/// (`not_indexed_pairs`: the code and the data files passed over for their extension, then the ignored paths, server
/// spec rule 46). The same pairs ride its `SyncScope`, so the finish of an owned sync writes them; a job step's caller
/// writes them in its own finish.
pub(crate) fn sync_repo_counted(
    root: &Path,
    store: &Store,
    options: &IndexOptions,
    search: &mut dyn SearchSink,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<(SyncResult, [(&'static str, String); 3]), StoreError> {
    let started = Instant::now();
    let owned = options
        .git
        .filter(|_| options.scope_digest.is_none() && !options.job_step)
        .map(|vcs| IndexOptions { scope_digest: Some(scope_digest(vcs, root)), ..options.clone() });
    let options = owned.as_ref().unwrap_or(options);
    let scan = options.scan.clone().unwrap_or_default();
    let mut stats = ScanSkipStats::default();
    let paths = scan_directory_with_options(root, &scan, None, Some(&mut stats));
    let not_indexed = not_indexed_pairs(&stats);
    let indexed_at = options.indexed_at.unwrap_or_else(now_ms);
    let mut mark = JobMark::open(store, indexed_at, options.job_step, options.step_begin)?;
    let mark_failed = Cell::new(false);
    let healed = store.heal_segment_vocab_if_empty_before(|| mark.mark(true).inspect_err(|_| mark_failed.set(true)));
    healed.err().filter(|_| mark_failed.get()).map_or(Ok(()), Err)?;
    heal_zero_node_rows(store, &mut || mark.mark(true))?;
    let records = store.all_files()?;
    let files_checked = paths.len();
    let candidates = merge_candidates(paths.clone(), records.into_iter().map(|record| {
        let never_parsed = never_parsed(&record);
        let stat = SourceStat { size: record.size, modified_at: record.modified_at };
        (record.path, record.content_hash, Some((stat, record.indexed_at)), never_parsed)
    }).collect());
    let run = SyncRun {
        root,
        store,
        options,
        indexed_at,
        cancel,
        started,
    };
    let scope = SyncScope {
        candidates,
        files_checked,
        scanned: Some(paths),
        full: true,
        not_indexed: Some(not_indexed.clone()),
    };
    let result = run_sync(&run, scope, mark, search, progress)?;
    Ok((result, not_indexed))
}
