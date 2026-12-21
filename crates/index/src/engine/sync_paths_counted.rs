use std::cell::Cell;
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use super::job_mark::JobMark;
use super::never_parsed::never_parsed;
use super::run_sync::run_sync;
use super::{stopped_result, ScopeVerdict};
use ::repo_state::engine::sync_candidate::SyncCandidate;
use super::sync_repo_counted::sync_repo_counted;
use super::sync_run::SyncRun;
use super::sync_scope::SyncScope;
use ::source_files::build_scope_ignore;
use ::source_files::ScopeIgnore;
use ::source_files::SourceStat;
use ::store::IndexCompletion;
use ::store::Store;
use ::store::StoreError;
use crate::now_ms;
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
    let building_layer = options.job_step && store.metadata(crate::overlay::OVERLAY_BUILD_KEY)?.as_deref() == Some("1");
    let mut candidates = Vec::with_capacity(named.len());
    for path in &named {
        if let Some(stopped) = stopped_result(cancel) {
            return Ok((stopped, None));
        }
        let (tracked_hash, tracked_stat, never_parsed) = match store.file_by_path(path)? {
            Some(record) => {
                let never_parsed = never_parsed(&record);
                let stat = SourceStat { size: record.size, modified_at: record.modified_at };
                (Some(record.content_hash), (!building_layer).then_some((stat, record.indexed_at)), never_parsed)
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
