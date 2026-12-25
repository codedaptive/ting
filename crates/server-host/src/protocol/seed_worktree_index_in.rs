use crate::builder::ask_for_queued_job;
use ::server_core::protocol::building_note::building_note;
use ::server_core::protocol::insert_bounded::insert_bounded;
use super::folder_database_path::folder_database_path;
use ::server_core::projects::folder_key;
use super::needs_builder_ensure::needs_builder_ensure;
use ::shared::git::canonical_path;
use ::shared::git::git_root_by_stat;
use ::server_core::anchor::index_root_admission;
use ::server_core::anchor::select_index_root_for_call;
use ::server_core::anchor::RepoAnchor;
use ::server_core::protocol::unbuilt_directory_note::unbuilt_directory_note;
use ::server_core::protocol::unseeded_worktree_note::unseeded_worktree_note;
use crate::builder::ProjectBuilder;
use crate::builder::ProjectEnsureOutcome;
use crate::engine::{Engine, OverlayOpen};
use super::CallReadiness;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use std::path::Path;

pub(super) fn seed_worktree_index_in(
    engine: &Engine,
    project_path: &Path,
    anchor: &RepoAnchor,
    cli_index_root: Option<&Path>,
    folder: Option<&str>,
    readiness: &mut CallReadiness,
    ask: bool,
) -> Result<Option<String>, String> {
    let Some(builder) = engine.builder.as_deref() else { return Ok(None) };
    let mut building_gate = |note: Option<String>, root: &Path| {
        if note.is_some() {
            if ask {
                ask_for_queued_job(builder, root, folder);
            }
            *readiness = CallReadiness::Building(root.to_owned());
        }
        note
    };
    if let Some(root) = cli_index_root {
        return ensure_cli_root(engine, builder, root, anchor, folder, building_gate);
    }
    let selected = select_index_root_for_call(project_path, true);
    let selected = selected.as_deref();
    let git = git_root_by_stat(project_path);
    if let Some(root) = git.as_deref().filter(|root| Some(*root) != selected) {
        if index_root_admission(anchor, root).is_none() {
            let needs = needs_builder_ensure(engine, builder, project_path, Some(root), folder);
            if let Some(gate) = engine.registered_overlay_open(root, &anchor.root, folder, needs) {
                return overlay_gate(gate, root, building_gate);
            }
        }
    }
    if selected.is_some_and(|root| index_root_admission(anchor, root).is_some()) {
        return Ok(None);
    }
    let needs = needs_builder_ensure(engine, builder, project_path, selected, folder);
    if let Some(root) = selected {
        if let Some(gate) = engine.registered_overlay_open(root, &anchor.root, folder, needs) {
            return overlay_gate(gate, root, building_gate);
        }
    }
    if needs {
        if let Some(note) = ensure_and_remember(engine, builder, project_path, &anchor.root, folder, selected, building_gate)? {
            return Ok(Some(note));
        }
    }
    if select_index_root_for_call(project_path, true).is_some() {
        return Ok(None);
    }
    let guidance = engine.builder_guidance.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(unbuilt) = guidance.unbuilt_directories.get(project_path) {
        return Ok(Some(unbuilt_directory_note(project_path, &unbuilt.root, unbuilt.unsafe_reason.as_deref())));
    }
    Ok(guidance.unseeded_worktrees.get(project_path).map(|worktree| unseeded_worktree_note(project_path, worktree)))
}

fn overlay_gate(
    gate: OverlayOpen,
    root: &Path,
    building_gate: impl FnOnce(Option<String>, &Path) -> Option<String>,
) -> Result<Option<String>, String> {
    match gate {
        OverlayOpen::Failed(message) => Err(message),
        OverlayOpen::Building(note) => Ok(building_gate(Some(note), root)),
        OverlayOpen::Finished => Ok(building_gate(None, root)),
    }
}

fn ensure_cli_root(
    engine: &Engine,
    builder: &dyn ProjectBuilder,
    root: &Path,
    anchor: &RepoAnchor,
    folder: Option<&str>,
    building_gate: impl FnOnce(Option<String>, &Path) -> Option<String>,
) -> Result<Option<String>, String> {
    if index_root_admission(anchor, root).is_some() {
        return Ok(None);
    }
    let needs = needs_builder_ensure(engine, builder, root, Some(root), folder);
    if let Some(gate) = engine.registered_overlay_open(root, &anchor.root, folder, needs) {
        return overlay_gate(gate, root, building_gate);
    }
    if needs {
        if let ProjectEnsureOutcome::Failed { message } = builder.ensure_in(root, &anchor.root, folder) {
            return Err(message);
        }
    }
    Ok(None)
}

fn ensure_and_remember(
    engine: &Engine,
    builder: &dyn ProjectBuilder,
    project_path: &Path,
    anchor_root: &Path,
    folder: Option<&str>,
    selected: Option<&Path>,
    building_gate: impl FnOnce(Option<String>, &Path) -> Option<String>,
) -> Result<Option<String>, String> {
    let server_folder = ::server_core::anchor::server_data_folder();
    let replacing = selected.is_some_and(|root| {
        ::store::Store::needs_rebuild(&folder_database_path(root, folder_key(root, folder).as_deref(), server_folder.as_deref()))
    });
    let outcome = builder.ensure_in(project_path, anchor_root, folder);
    if let ProjectEnsureOutcome::Building { root } = &outcome {
        let lock = ::builder::read_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
        if replacing || lock.as_ref().is_some_and(|lock| lock.mode == "cold-build") {
            return Ok(building_gate(Some(building_note(root)), root));
        }
        if select_index_root_for_call(project_path, true).is_some_and(|selected| canonical_path(&selected) == canonical_path(root))
            || lock.is_some_and(|lock| lock.mode == "rebuild")
        {
            return Ok(None);
        }
        return Ok(building_gate(Some(building_note(root)), root));
    }
    let (worktree, unbuilt) = match outcome {
        ProjectEnsureOutcome::None { unbuilt: Some(unbuilt), .. } => (None, Some(unbuilt)),
        ProjectEnsureOutcome::None { worktree, unbuilt: None } => {
            (worktree.or_else(|| git_root_by_stat(project_path)), None)
        }
        ProjectEnsureOutcome::Ready { .. } => (None, None),
        ProjectEnsureOutcome::Failed { message } => return Err(message),
        ProjectEnsureOutcome::Building { .. } => unreachable!(),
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
    Ok(None)
}
