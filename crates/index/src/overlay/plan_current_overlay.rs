use std::collections::BTreeSet;
use std::path::Path;

use super::absent_own_rows::absent_own_rows;
use super::apply_sparse_rule::apply_sparse_rule;
use super::held_or_recorded::held_or_recorded;
use super::named_path_changes::named_path_changes;
use super::overlay_snapshot::overlay_snapshot;
use super::read_held_paths::read_held_paths;
use super::layer_base_commit_key::LAYER_BASE_COMMIT_KEY;
use super::left_out_changes::left_out_changes;
use super::sparse_membership::SparseMembership;
use super::run_beside::run_beside;
use super::OverlayError;
use crate::{indexed_dirty_paths, IndexOptions, INDEXED_AT_COMMIT_KEY};
use ::repo_state::{links_into, Revision, Vcs};
use ::source_files::{build_scope_ignore, ScanConfig, ScopeIgnore};
use ::store::Store;
use ::watcher::project_index::project_scan_config;
use ::watcher::ChangeSet;

type CurrentOverlayPlan = (
    ScanConfig,
    ScopeIgnore,
    ChangeSet,
    BTreeSet<String>,
    Revision,
    String,
    BTreeSet<String>,
    BTreeSet<String>,
);

pub(super) fn plan_current_overlay(
    handle: &Store,
    vcs: &dyn Vcs,
    root: &Path,
    paths: Option<&[String]>,
    options: &IndexOptions,
    membership: &SparseMembership<'_>,
) -> Result<CurrentOverlayPlan, OverlayError> {
    let held = read_held_paths(handle, root);
    let from = handle
        .metadata(INDEXED_AT_COMMIT_KEY)
        .map_err(OverlayError::Store)?
        .map(Revision)
        .ok_or(OverlayError::NoRevision)?;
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
    let parent = handle.own_metadata(LAYER_BASE_COMMIT_KEY).map_err(OverlayError::Store)?;
    let parent = parent.as_deref().filter(|rev| !rev.is_empty());
    let committed = left_out_changes(vcs, root, parent, &head, membership)?;
    let (changes, mut left_out) = apply_sparse_rule(changes, &gone, &committed, membership, &on_disk);
    if parent.is_none() {
        left_out.clear();
    }
    Ok((scan, scope, changes, left_out, head, checkpoint, candidates, committed))
}
