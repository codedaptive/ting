//! The server's ensure gate and the lifecycle guidance a call must answer before its handler runs, in one folder.

use tool_protocol::Projects;
use ::server_core_wire::protocol::building_note::building_note;
use ::server_core_tools::protocol::insert_bounded::insert_bounded;
use super::needs_builder_ensure::needs_builder_ensure;
use ::root_api::RepoAnchor;
use ::project_roots::{index_root_admission, select_index_root_for_call};
use ::server_core_wire::protocol::unbuilt_directory_note::unbuilt_directory_note;
use ::server_core_wire::protocol::unseeded_worktree_note::unseeded_worktree_note;
use builder_protocol::EnsureOutcome;
use server_builder_api::ProjectBuilder;
use crate::engine::Engine;
use ::host_lock_rebuild::REBUILD_LOCK_FILE;
use std::path::Path;

/// None lets the handler run. Every builder call is asked in the folder `folder` keys (None: the server's own; a
/// name: another folder, `server_core_projects::projects::folder_key`'s key), and so is the rebuild fence read.
///
/// `cli_index_root` None (an MCP call, which `seed_worktree_index` asks in the server's own folder): the gate works
/// on the server's own index selection for `project_path`. Building answers the building note only when there is
/// no index at the outcome root to answer from: the selection finds no index, or one at another root. When the
/// selected index is at the outcome root itself (the tool answers from it, naming its state: spec rule 56), or a
/// decoded rebuild.pid record at the outcome root has mode `rebuild`, the gate leaves remembered guidance as it is
/// and continues disk selection, then guidance or the handler. Remembered guidance applies only if selection still
/// finds no own index after ensure: the builder can create one during that call even while answering None. A selected
/// index the session's anchor refuses is never held: ensure is skipped and the handler runs, so the tool's own
/// admission answers (the fork checks this first too, in `awaitProjectGate`).
///
/// `cli_index_root` Some (a CLI command's or CLI tool call's picked root): the server's own selection does not apply
/// (spec rule 39). A root the anchor refuses is left to the tool's own admission; otherwise a root not yet open and held in `folder` is
/// ensured as itself there, so the server holds it. Whatever the outcome, no guidance is recorded and no note
/// answers: the handler runs on that root, and the CLI's own warning tells of a rebuild in progress.
pub(super) fn seed_worktree_index_in(
    engine: &Engine,
    project_path: &Path,
    anchor: &RepoAnchor,
    cli_index_root: Option<&Path>,
    folder: Option<&str>,
) -> Option<String> {
    let builder = engine.builder.as_deref()?;
    if let Some(root) = cli_index_root {
        // `root` stands in for `project_path`: the index the command picked is the one to ensure, whatever start
        // below it the call names (blast and orphans send their start path; explore, node and suspects send the
        // root itself), so needs_builder_ensure's git entry below the index is not asked.
        if index_root_admission(engine.projects.root_probe(), anchor, root).is_none() && needs_builder_ensure(engine, builder, root, Some(root), folder) {
            builder.ensure_in(root, &anchor.root, folder);
        }
        return None;
    }
    let selected = select_index_root_for_call(engine.projects.root_probe(), project_path, true);
    if !selected.as_deref().is_some_and(|root| index_root_admission(engine.projects.root_probe(), anchor, root).is_some())
        && needs_builder_ensure(engine, builder, project_path, selected.as_deref(), folder)
    {
        if let Some(note) = ensure_and_remember(engine, builder, project_path, &anchor.root, folder) {
            return Some(note);
        }
    }
    if select_index_root_for_call(engine.projects.root_probe(), project_path, true).is_some() {
        return None;
    }
    let guidance = engine.builder_guidance.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(unbuilt) = guidance.unbuilt_directories.get(project_path) {
        return Some(unbuilt_directory_note(project_path, Path::new(&unbuilt.root), unbuilt.unsafe_reason.as_deref()));
    }
    guidance.unseeded_worktrees.get(project_path).map(|worktree| unseeded_worktree_note(project_path, worktree))
}

/// Ensures `project_path` in `folder` and records the outcome's guidance; Some is the building note to answer with.
/// A Building outcome records nothing: it answers the note unless the server's own selection for `project_path`
/// finds an index at the Building root (the handler answers from it) or a rebuild there has mode `rebuild`.
fn ensure_and_remember(
    engine: &Engine,
    builder: &dyn ProjectBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync>,
    project_path: &Path,
    anchor_root: &Path,
    folder: Option<&str>,
) -> Option<String> {
    let outcome = builder.ensure_in(project_path, anchor_root, folder);
    if let EnsureOutcome::Building { root } = &outcome {
        let root = Path::new(root);
        let probe = engine.projects.root_probe();
        if select_index_root_for_call(probe, project_path, true)
            .is_some_and(|selected| probe.canonical(&selected) == probe.canonical(root))
            || ::builder_folder::read_writer_lock_in(root, folder, REBUILD_LOCK_FILE).is_some_and(|lock| lock.mode == "rebuild")
        {
            return None;
        }
        return Some(building_note(root));
    }
    let (worktree, unbuilt) = match outcome {
        EnsureOutcome::NoIndex { unbuilt: Some(unbuilt), .. } => (None, Some(unbuilt)),
        EnsureOutcome::NoIndex { worktree, unbuilt: None } => {
            (worktree.map(Into::into).or_else(|| engine.projects.root_probe().marker_root(project_path)), None)
        }
        EnsureOutcome::Ready { .. } => (None, None),
        EnsureOutcome::Building { .. } => unreachable!(),
    };
    let mut guidance = engine.builder_guidance.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(unbuilt) = unbuilt {
        insert_bounded(&mut guidance.unbuilt_directories, project_path.to_path_buf(), unbuilt);
    } else {
        guidance.unbuilt_directories.remove(project_path);
    }
    if let Some(worktree) = worktree {
        insert_bounded(&mut guidance.unseeded_worktrees, project_path.to_path_buf(), worktree);
    } else {
        guidance.unseeded_worktrees.remove(project_path);
    }
    None
}

/// `seed_worktree_index_in` for an MCP call: in the server's own folder (folder key None), on the server's own index
/// selection (no CLI index root). None lets the handler run, Some is the note to answer with instead.
pub(super) fn seed_worktree_index(
    engine: &Engine,
    project_path: &Path,
    anchor: &RepoAnchor,
) -> Option<String> {
    seed_worktree_index_in(engine, project_path, anchor, None, None)
}
