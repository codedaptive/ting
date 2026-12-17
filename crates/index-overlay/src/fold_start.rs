//! `fold_start`: choose the paths a fold syncs, and write the fold mark when the fold is begun at its start.

use std::collections::BTreeSet;
use std::path::Path;

use crate::fold_is_idle::fold_is_idle;
use crate::fold_plan::FoldPlan;
use crate::overlay_error::OverlayError;
use crate::write_fold_mark::write_fold_mark;
use crate::overlay_build_key::FOLD_IN_KEY;
use index_changes::heal_zero_node_rows;
use index_git::scope_digest;
use index_git::{indexed_dirty_paths, SCOPE_DIGEST_KEY};
use graph_data::status::INDEXED_AT_COMMIT_KEY;
use ccvcslib::{ChangedPath, Revision, Vcs};
use graph_data::IndexCompletion;
use store_handle::Store;
use watcher_scope::{is_in_data_folder, is_scope_file};
use watcher_bursts::ChangeSet;

/// The fold's plan, or `None` when no fold is under way and either HEAD is the commit the base records or
/// `fold_is_idle` finds nothing to fold (the scope digest changed, or no path changed and none is dirty now or held
/// as uncommitted by the base). Nothing is written then, no job begun: the caller's whole-tree sync (`sync_base`)
/// reconciles the tree by content hash, so with HEAD unmoved a dirty tree whose rows already match writes nothing, and
/// a dirty file edited again is still caught. The fold starts from the mark's old commit when `FOLD_IN_KEY` holds one
/// (an unfinished fold, resumed whatever `Store::completion` says, since the fold's own job left it incomplete), else
/// from `INDEXED_AT_COMMIT_KEY`. Without a mark, a base whose last job did not finish (`IndexCompletion::Incomplete`)
/// or that records none (`Unrecorded`, an index made before server spec rule 56) is `OverlayError::NoRevision`, so the
/// caller's whole-tree sync finishes it (rule 56); so are no commit and a mark that does not read back. The paths are
/// those `changed_between` that commit and HEAD, the mark's paths, the uncommitted paths the index held at that commit
/// (`indexed_dirty_paths`; without a mark only, since the mark's paths already hold them, and an untrusted set is
/// `NoRevision`), the paths dirty now, and the paths of the healed rows (below). A path inside an index data folder
/// (`is_in_data_folder` for `folder`, the folder the base is kept in) is in no index's tree: it is dropped from each
/// set as it is read, so it neither keeps a fold from being idle nor is ever a scope file.
///
/// The fold's job (`Store::begin_index_job`, the incomplete mark that `fold_stamp`'s
/// `Store::finish_index_job_removing` clears) is set before its first row write, and its fold mark (old commit and
/// paths, under `FOLD_IN_KEY`, `write_fold_mark`) before the sync's first row write, so after the heal's deletes
/// below; both only for a fold that writes a row (server spec rules 52 and 56). A resumed fold is begun already: the
/// fold it resumes set the incomplete mark. Otherwise healing the base's wiped zero-node rows (`heal_zero_node_rows`) begins
/// the job right before its first delete. A begun fold writes its fold mark here, after the heal; the healed paths join
/// the fold's, so the sync extracts them again. A fold neither resumed nor healed is not begun (`FoldPlan::begun`):
/// `fold_in` begins it and writes its mark right before the sync's first row write, and a fold that writes no row
/// begins nothing. The recorded commit and dirty set stay as the last finished job left them until `fold_stamp`
/// replaces them: mid-fold the base names its last finished revision, and the incomplete mark and the fold mark say
/// its rows are mid-job (server spec rules 55 and 56). A fold that stops before its stamp is folded again over the same
/// paths, healed ones included, from the mark's commit. The plan's change set
/// names the paths; it asks for a whole-tree reconcile (`full_rescan`) when any of them is a scope file
/// (`is_scope_file`), committed, held or dirty, or, on a resumed fold, when the scope digest (`scope_digest`), read
/// first of all, differs from the one the base records under `SCOPE_DIGEST_KEY`. A base that records no digest, or an
/// empty one, reads as changed. The digest covers the scope files git does not report as paths (`.git/info/exclude`,
/// git's `core.excludesFile`), so an edit to them made while nothing watched is applied too: rows the new scope
/// excludes are removed and the folded base answers as one index synced with the same changes (server spec rule 11).
/// The plan carries the digest for `fold_stamp` to record. With no fold under way there is no plan when there is
/// nothing to fold or the digest changed: the caller's whole-tree sync (`sync_base`) reads the scope afresh and records
/// its digest. `updated_at` stamps the metadata and the mark.
pub(super) fn fold_start(
    store: &Store,
    vcs: &dyn Vcs,
    root: &Path,
    folder: &str,
    updated_at: i64,
) -> Result<Option<FoldPlan>, OverlayError> {
    let scope_digest = scope_digest(vcs, root);
    let scope_changed = store.metadata(SCOPE_DIGEST_KEY).map_err(OverlayError::Store)?.as_ref() != Some(&scope_digest);
    let mark = read_mark(store)?;
    let unmarked = mark.is_none();
    let from = match &mark {
        Some((from, _)) => from.clone(),
        None => unmarked_from(store)?,
    };
    let head = vcs.revision(root).map_err(OverlayError::Vcs)?;
    let held = outside_data_folder(
        match mark {
            Some((_, paths)) => paths,
            None if from == head.0 => return Ok(None),
            None => indexed_dirty_paths(store, &from).map_err(|e| OverlayError::Store(e.into()))?.ok_or(OverlayError::NoRevision)?,
        },
        folder,
    );
    let dirty = outside_data_folder(vcs.dirty_paths(root).map_err(OverlayError::Vcs)?, folder);
    let committed: Vec<ChangedPath> = vcs
        .changed_between(root, &Revision(from.clone()), &head)
        .map_err(OverlayError::Vcs)?
        .into_iter()
        .filter(|change| !is_in_data_folder(&change.path, folder))
        .collect();
    if fold_is_idle(unmarked, scope_changed, &committed, &held, &dirty) {
        return Ok(None);
    }
    let mut paths: BTreeSet<String> =
        committed.into_iter().map(|change| change.path).chain(held).chain(dirty.iter().cloned()).collect();
    let healed = heal_zero_node_rows(store, &mut || if unmarked { store.begin_index_job(updated_at).map_err(Into::into) } else { Ok(()) })
        .map_err(|e| OverlayError::Store(e.into()))?;
    let begun = !unmarked || !healed.is_empty();
    paths.extend(outside_data_folder(healed, folder));
    let paths: Vec<String> = paths.into_iter().collect();
    if begun {
        write_fold_mark(store, &from, &paths, updated_at).map_err(OverlayError::Store)?;
    }
    let full_rescan = scope_changed || paths.iter().any(|path| is_scope_file(path, folder));
    let changes = ChangeSet { added: Vec::new(), changed: paths, removed: Vec::new(), full_rescan };
    Ok(Some(FoldPlan { head, changes, dirty, scope_digest, from, begun }))
}

/// `paths` without those inside an index data folder of the index kept in `folder` (`is_in_data_folder`).
pub(super) fn outside_data_folder(paths: Vec<String>, folder: &str) -> Vec<String> {
    paths.into_iter().filter(|path| !is_in_data_folder(path, folder)).collect()
}

/// The commit a fold with no mark of its own starts from: the base's `INDEXED_AT_COMMIT_KEY`, when its last job
/// finished (`IndexCompletion::Complete`) and the commit is non-empty; else `NoRevision`.
fn unmarked_from(store: &Store) -> Result<String, OverlayError> {
    if store.completion().map_err(OverlayError::Store)? != IndexCompletion::Complete {
        return Err(OverlayError::NoRevision);
    }
    store
        .metadata(INDEXED_AT_COMMIT_KEY)
        .map_err(OverlayError::Store)?
        .filter(|commit| !commit.is_empty())
        .ok_or(OverlayError::NoRevision)
}

/// The fold under way as (old commit, paths); `None` when `FOLD_IN_KEY` is empty or absent. A mark that is not the
/// `{"from", "paths"}` object, or whose commit is empty, is `NoRevision`: the caller's whole-tree sync is always right.
fn read_mark(store: &Store) -> Result<Option<(String, Vec<String>)>, OverlayError> {
    let text = store.metadata(FOLD_IN_KEY).map_err(OverlayError::Store)?.unwrap_or_default();
    if text.is_empty() {
        return Ok(None);
    }
    let value: serde_json::Value = serde_json::from_str(&text).map_err(|_| OverlayError::NoRevision)?;
    let from = value.get("from").and_then(|from| from.as_str()).filter(|from| !from.is_empty());
    let paths = value
        .get("paths")
        .and_then(|paths| paths.as_array())
        .and_then(|list| list.iter().map(|path| path.as_str().map(String::from)).collect::<Option<Vec<_>>>());
    match (from, paths) {
        (Some(from), Some(paths)) => Ok(Some((from.to_string(), paths))),
        _ => Err(OverlayError::NoRevision),
    }
}
