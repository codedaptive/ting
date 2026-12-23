use std::cell::Cell;
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use ::shared::stop_requested;

use super::absent_own_rows::absent_own_rows;
use super::apply_sparse_rule::apply_sparse_rule;
use super::held_or_recorded::held_or_recorded;
use super::layer_base_commit_key::LAYER_BASE_COMMIT_KEY;
use super::layer_finish_due::layer_finish_due;
use super::left_out_returning::left_out_returning;
use super::named_path_changes::named_path_changes;
use super::overlay_snapshot::overlay_snapshot;
use super::read_held_paths::read_held_paths;
use super::read_sparse_membership::read_sparse_membership;
use super::record_required_chain::record_required_chain;
use super::refresh_layer::refresh_layer;
use super::return_to_base::return_to_base;
use super::run_beside::run_beside;
use super::sync_overlay::sync_overlay;
use super::take_returning::take_returning;
use super::{OverlayError, LAYER_SCOPE_DIGEST_KEY};
use crate::engine::classify_path;
use crate::{
    files_per_batch_or_cold, indexed_dirty_paths, now_ms, sync_paths, IndexOptions, NoSearchSink,
    SyncResult, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY,
};
use ::repo_state::engine::path_change::PathChange;
use ::repo_state::{links_into, Revision, Vcs};
use ::source_files::build_scope_ignore;
use ::store::{IndexCompletion, StateRead, Store, StoreBatch, StoreError};
use ::watcher::project_index::project_scan_config;

pub fn sync_current_overlay(
    handle: &Store,
    vcs: &dyn Vcs,
    root: &Path,
    paths: Option<&[String]>,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, OverlayError> {
    if handle.own_completion().map_err(OverlayError::Store)? != IndexCompletion::Complete {
        let base = base_revision(handle)?;
        return sync_overlay(handle, vcs, root, &base, options, &mut |_| {}, cancel, false);
    }
    let held = read_held_paths(handle, root);
    let recorded = |key| {
        handle
            .metadata(key)
            .map_err(OverlayError::Store)?
            .ok_or(OverlayError::NoRevision)
    };
    let from = Revision(recorded(INDEXED_AT_COMMIT_KEY)?);
    let digest = recorded(LAYER_SCOPE_DIGEST_KEY)?;
    let previous = indexed_dirty_paths(handle, &from.0)
        .map_err(OverlayError::Store)?
        .unwrap_or_default();
    let on_disk = |path: &str| root.join(path).symlink_metadata().is_ok();
    let scan = project_scan_config(root, options.scan.as_ref());
    let (scope, built) = run_beside(
        || build_scope_ignore(root, &scan, None),
        || -> Result<_, OverlayError> {
            Ok(match paths {
                Some(named) => {
                    let dirty = vcs.dirty_paths(root).map_err(OverlayError::Vcs)?;
                    let (mut changes, kept) = named_path_changes(named, &previous, &dirty, &on_disk);
                    let targets: BTreeSet<&str> = named.iter().map(String::as_str).collect();
                    changes
                        .changed
                        .extend(links_into(vcs, root, &targets, &on_disk).map_err(OverlayError::Vcs)?);
                    let checkpoint = serde_json::json!({"commit": from.0, "paths": kept}).to_string();
                    let candidates = named
                        .iter()
                        .filter(|p| held.contains(*p))
                        .cloned()
                        .collect();
                    (
                        changes,
                        dirty.into_iter().collect(),
                        Revision(from.0.clone()),
                        checkpoint,
                        candidates,
                    )
                }
                None => {
                    let (mut changes, head, checkpoint) =
                        overlay_snapshot(vcs, root, &from, &on_disk).map_err(OverlayError::Vcs)?;
                    let gone: BTreeSet<String> = changes.removed.iter().cloned().collect();
                    changes
                        .changed
                        .extend(held_or_recorded(previous, &held, &on_disk));
                    changes.changed.extend(
                        absent_own_rows(&held, &on_disk, &mut |p| handle.file_by_path(p).map(|r| r.is_some()))
                            .map_err(OverlayError::Store)?,
                    );
                    (changes, gone, head, checkpoint, held)
                }
            })
        },
    );
    let (changes, gone, head, checkpoint, candidates) = built?;
    let membership = read_sparse_membership(vcs, root);
    let (mut changes, left_out_missing) = apply_sparse_rule(changes, &gone, &membership, &on_disk);
    let stamp = options.indexed_at.unwrap_or_else(now_ms);
    let begun = Cell::new(false);
    let begin = || -> Result<(), StoreError> {
        if begun.get() {
            return Ok(());
        }
        handle.begin_index_job(stamp)?;
        begun.set(true);
        Ok(())
    };
    let mut returning = take_returning(
        &mut changes,
        &candidates,
        &mut |p| handle.file_by_path(p),
        &mut |p| handle.base_file_hash(p),
        &|p, hash, stat| {
            classify_path(root, p, Some(hash), stat, false, true) == PathChange::Unchanged
        },
    )
    .map_err(OverlayError::Store)?;
    returning.extend(
        left_out_returning(
            &left_out_missing,
            &mut |p| Ok(candidates.contains(p) && handle.file_by_path(p)?.is_some()),
            &mut || {
                let parent = handle.own_metadata(LAYER_BASE_COMMIT_KEY).ok()??;
                if parent.is_empty() {
                    return None;
                }
                vcs.changed_between(root, &Revision(parent), &head)
                    .ok()
                    .map(|changes| changes.into_iter().map(|change| change.path).collect())
            },
        )
        .map_err(OverlayError::Store)?,
    );
    returning.sort();
    returning.dedup();
    if !returning.is_empty() {
        begin().map_err(OverlayError::Store)?;
        return_to_base(handle, &returning, stamp).map_err(OverlayError::Store)?;
    }
    let sync_options = IndexOptions {
        scan: Some(scan),
        git: None,
        job_step: true,
        step_begin: Some(&begin),
        files_per_batch: files_per_batch_or_cold(options.files_per_batch),
        ..options.clone()
    };
    let mut result = sync_paths(
        root,
        handle,
        &changes,
        &sync_options,
        Some(&scope),
        &mut NoSearchSink,
        &mut |_| {},
        cancel,
    )
    .map_err(OverlayError::Store)?;
    if layer_finish_due(&result, cancel) {
        let base_changed = returning.into_iter().collect();
        if refresh_layer(
            handle,
            root,
            stamp,
            &base_changed,
            &|p| std::fs::read_to_string(root.join(p)).ok(),
            &begin,
            &|| stop_requested(cancel),
        )
        .map_err(OverlayError::Store)?
        {
            result.mark_cancelled();
            return Ok(result);
        }
        let metadata = [
            (INDEXED_AT_COMMIT_KEY, head.0.as_str()),
            (INDEXED_DIRTY_PATHS_KEY, checkpoint.as_str()),
            (LAYER_SCOPE_DIGEST_KEY, digest.as_str()),
        ];
        if begun.get() {
            handle
                .finish_index_job_removing(&StoreBatch::default(), &metadata, &[], stamp)
                .map_err(OverlayError::Store)?;
        } else if head != from || recorded(INDEXED_DIRTY_PATHS_KEY)? != checkpoint {
            handle
                .write_batch_with_metadata(&StoreBatch::default(), &metadata, stamp)
                .map_err(OverlayError::Store)?;
        }
        record_required_chain(handle, Some(&result), vcs, root)?;
    } else if result.success {
        result.mark_cancelled();
    }
    Ok(result)
}

fn base_revision(handle: &Store) -> Result<Revision, OverlayError> {
    let states = match handle
        .read_one_state(|_| Ok(()))
        .map_err(OverlayError::Store)?
    {
        StateRead::Read { states, .. } => states,
        StateRead::Unsettled { .. } => return Err(OverlayError::BaseMoving),
    };
    states
        .get(1)
        .and_then(|base| base.recorded_revision.clone())
        .filter(|revision| !revision.is_empty())
        .map(Revision)
        .ok_or(OverlayError::NoRevision)
}
