//! `sync_paths_counted`: `sync_paths`, with the not-indexed counts when it walked the whole tree.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use crate::job_mark::JobMark;
use index_changes::never_parsed;
use crate::run_sync::run_sync;
use index_changes::ScopeVerdict;
use ::repo_state_candidates::sync_candidate::SyncCandidate;
use crate::sync_repo_counted::sync_repo_counted;
use index_sync::SyncRun;
use crate::sync_scope::SyncScope;
use ::source_files::build_scope_ignore;
use ::source_files::ScopeIgnore;
use ::source_files::SourceStat;
use ::store::IndexCompletion;
use ::store::Store;
use ::store::StoreError;
use index_types::now_ms;
use ::watcher::ChangeSet;
use index_types::IndexOptions;
use index_types::IndexProgress;
use ::search::SearchSink;
use index_sync::SyncResult;

/// `sync_paths`, which has the full contract, also handing back the not-indexed counts of a whole-tree walk: the
/// pairs `sync_repo_counted` tallied when the sync was routed there, `None` for a named-path sync, which leaves the
/// stored counts (server spec rule 46).
#[allow(clippy::too_many_arguments)] // sync_repo's six plus the change set and the matcher: no natural grouping.
pub fn sync_paths_counted(
    root: &Path,
    store: &Store,
    changes: &ChangeSet,
    options: &IndexOptions,
    scope: Option<&ScopeIgnore>,
    search: &mut dyn SearchSink,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<(SyncResult, Option<[(&'static str, String); 3]>), StoreError> {
    if changes.full_rescan || (!options.job_step && store.own_completion()? != IndexCompletion::Complete) {
        return sync_repo_counted(root, store, options, search, progress, cancel)
            .map(|(result, not_indexed)| (result, Some(not_indexed)));
    }
    let started = Instant::now();
    let scan = options.scan.clone().unwrap_or_default();
    let named: BTreeSet<&String> = changes
        .added
        .iter()
        .chain(&changes.changed)
        .chain(&changes.removed)
        .collect();
    let built;
    let scope = match scope {
        Some(scope) => scope,
        None => {
            built = build_scope_ignore(root, &scan, None);
            &built
        }
    };
    let overrides = Some(&scan.overrides);
    let mut candidates = Vec::with_capacity(named.len());
    for path in &named {
        let (tracked_hash, tracked_stat, never_parsed) = match store.file_by_path(path)? {
            Some(record) => {
                let never_parsed = never_parsed(&record);
                (Some(record.content_hash), Some(SourceStat { size: record.size, modified_at: record.modified_at }), never_parsed)
            }
            None => (None, None, false),
        };
        let in_scope = ScopeVerdict::of(path, root, overrides, scope) == ScopeVerdict::InScope;
        candidates.push(SyncCandidate {
            path: path.to_string(),
            tracked_hash,
            tracked_stat,
            never_parsed,
            in_scope,
        });
    }
    let indexed_at = options.indexed_at.unwrap_or_else(now_ms);
    let mut mark = JobMark::open(store, indexed_at, options.job_step, options.step_begin)?;
    let mark_failed = Cell::new(false);
    let healed = store.heal_segment_vocab_if_empty_before(|| mark.mark(true).inspect_err(|_| mark_failed.set(true)));
    healed.err().filter(|_| mark_failed.get()).map_or(Ok(()), Err)?;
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
        files_checked: named.len(),
        scanned: None,
        full: false,
        not_indexed: None,
    };
    run_sync(&run, scope, mark, search, progress).map(|result| (result, None))
}
