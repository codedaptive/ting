//! `fold_in`: bring a base index up to the revision that landed, syncing the paths that changed (the whole tree
//! when one of them is a scope file or, on a resumed fold, the scope digest differs).

use std::cell::Cell;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use crate::fold_start::fold_start;
use crate::fold_stamp::fold_stamp;
use crate::overlay_error::OverlayError;
use crate::write_fold_mark::write_fold_mark;
use crate::overlay_build_key::FOLD_IN_KEY;
use index_project::{settle_search, sync_project_with_store_counted};
use index_time::epoch_ms;
use index_types::{IndexOptions};
use index_data::IndexProgress;
use index_sync::SyncResult;
use ccvcslib::Vcs;
use search_writer::SearchWriter;
use ::source_files::env_index_folder;
use store_handle::Store;
use store_kit::StoreError;

/// Folds what landed at `root` into `store`, the base index: the paths changed between the commit the base records and
/// the revision checked out now, plus the uncommitted paths it held, those dirty now and the paths of the wiped
/// zero-node rows `fold_start` heals (before its fold mark is written), are synced with `sync_project_with_store_counted` (the project's scan config, and
/// `search`, the caller's search writer, fed), as a whole-tree reconcile when one of them is a scope file or, on a resumed
/// fold, the scope digest read at the fold's start differs from the base's (server spec rule 11); then the landed revision is
/// recorded, with that digest and the walk's not-indexed counts (server spec rule 46) after a whole-tree reconcile.
/// `None` when no fold is under way and HEAD is the base's commit, the scope digest
/// differs from the base's, or no path changed between the base's commit and the revision checked out now and no path
/// is dirty now or held (`fold_start` returns no plan; the caller's whole-tree sync handles it). Rows go first and the landed
/// revision is recorded last, only after those paths are synced and only when the sync succeeded and was not cancelled. Until then the base keeps naming its last finished
/// revision, under the incomplete mark and the fold mark once the fold is begun, so an unfinished fold that wrote a row
/// leaves both set; `base_claim`, through `catch_up_overlay` and the builder's `read_layer_currency`, reads the fold
/// mark as a moved base and the incomplete mark as a job under way. The next `fold_in` syncs the same paths again. The
/// sync runs with `options.git` off, since this function owns the git keys, and as a job step (`job_step`), since the
/// fold is one job, begun before its first row write (server spec rules 52 and 56): by the fold `fold_start` resumes
/// (it set the incomplete mark) or by `fold_start` when it heals a row, else by the sync's `step_begin` hook, which
/// right before the sync's first row write begins the job (`Store::begin_index_job`) and then writes the fold mark
/// (`write_fold_mark`), so a fold cut short after its first row leaves the base incomplete and the mark it folds again
/// from (rule 56). Once the sync succeeds, the writer in `search` is brought up to the store first and `fold_stamp` then
/// finishes a begun fold's job; a fold whose sync wrote no row is never begun, and its stamp is one write with no mark
/// and no raised write count, which also clears a copied-in mark (server spec rule 55). A failed or cancelled sync of a
/// fold never begun leaves nothing of the fold's written.
/// `options.indexed_at`, or the clock, stamps the metadata. The base's own folder, kept out of every path set, is
/// `options.scan`'s `index_folder`, else the folder selected by `CCTING_DIR`.
/// Before `fold_stamp`, a resumed fold (`FOLD_IN_KEY` held a mark before `fold_start`) has the writer in `search`
/// rebuilt from the store (`rebuild_search`, which stamps the store's content revision), since the fold it resumes may
/// have written rows whose batch was never sent and the resumed sync finds those paths unchanged; a fold not resumed
/// has the writer stamped at the content revision (`stamp_batch`), which covers a fold step that sent no batch. Either
/// way the search index holds the rows the store holds, with their stamp, before the job finishes (server spec rule
/// 56). `fold_stamp` writes metadata only, so it moves `Store::revision` and not the content revision, and the stamp
/// stays current. A warning from that rebuild or stamp is in the result's warnings, and the writer is then discarded
/// and dropped (its discard warning added), so no writer whose batch failed goes back; the finish still runs, since a
/// search index that fails to update does not hold it back (rule 56).
/// `OverlayError::NoRevision` means there is no set of paths to fold, or a base whose last job did not finish, and the
/// caller runs a whole-tree sync.
pub fn fold_in(
    root: &Path,
    store: &Store,
    vcs: &dyn Vcs,
    options: &IndexOptions,
    search: &mut Option<SearchWriter>,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<Option<SyncResult>, OverlayError> {
    let updated_at = options.indexed_at.unwrap_or_else(|| epoch_ms(std::time::SystemTime::now()));
    let folder = options.scan.as_ref().map_or_else(env_index_folder, |scan| scan.index_folder.clone());
    let resumed = store.metadata(FOLD_IN_KEY).map_err(OverlayError::Store)?.is_some_and(|mark| !mark.is_empty());
    let Some(mut plan) = fold_start(store, vcs, root, &folder, updated_at)? else {
        return Ok(None);
    };
    let begun = Cell::new(false);
    let begin = || -> Result<(), StoreError> {
        store.begin_index_job(updated_at)?;
        write_fold_mark(store, &plan.from, &plan.changes.changed, updated_at)?;
        begun.set(true);
        Ok(())
    };
    let step_begin: Option<&dyn Fn() -> Result<(), StoreError>> = if plan.begun { None } else { Some(&begin) };
    let sync_options = IndexOptions { git: None, job_step: true, step_begin, ..options.clone() };
    let (mut result, not_indexed) =
        sync_project_with_store_counted(root, store, search, &plan.changes, &sync_options, progress, cancel)
            .map_err(|error| OverlayError::Store(error.error))?;
    plan.begun |= begun.get();
    if result.success && !result.cancelled {
        search_before_finish(store, search, resumed, &mut result.warnings);
        fold_stamp(store, vcs, root, &folder, &plan, &result.failed, not_indexed.as_ref(), updated_at)?;
    }
    Ok(Some(result))
}

/// Brings the writer in `search`, if any, up to `store` before the fold's finish: rebuilt from the store and stamped
/// (`rebuild_search`) when `resumed`, else stamped at the store's content revision now (`stamp_batch`); on a warning,
/// pushes it to `warnings` and discards and drops the writer (`settle_search`), adding its discard warning.
fn search_before_finish(store: &Store, search: &mut Option<SearchWriter>, resumed: bool, warnings: &mut Vec<String>) {
    let Some(warning) = search.as_mut().and_then(|writer| {
        if resumed {
            index_search::rebuild_search(store, writer)
        } else {
            index_search::stamp_batch(store, writer)
        }
    }) else {
        return;
    };
    warnings.push(warning);
    warnings.extend(settle_search(search.take(), store.path(), true).1);
}
