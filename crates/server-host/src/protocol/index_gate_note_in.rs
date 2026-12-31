use super::folder_database_path::folder_database_path;
use super::needs_builder_ensure::needs_builder_ensure;
use super::CallReadiness;
use crate::builder::{queued_place_of, ProjectBuilder, ProjectEnsureOutcome};
use crate::engine::Engine;
use ::store::location::REBUILD_LOCK_FILE;
use ::server_core::anchor::index_root_admission;
use ::server_core::anchor::RepoAnchor;
use ::server_core::protocol::building_note::building_note;
use ::server_core::protocol::insert_bounded::insert_bounded;
use ::server_core::protocol::unbuilt_directory_note::unbuilt_directory_note;
use ::server_core::protocol::{lineage_guidance, queued_building_note, ToolResult};
use ::shared::git::canonical_path;
use ::shared::git::git_root_by_stat;
use ::shared::sensitive_path::sensitive_directory_refusal;
use ::tool_support::handlers::error_result;
use ::tool_support::registry::refuse_sensitive_path;
use serde_json::json;
use std::path::Path;

pub(super) fn index_gate_note_in(
    engine: &Engine,
    project_path: &Path,
    anchor: &RepoAnchor,
    cli_index_root: Option<&Path>,
    folder: Option<&str>,
    readiness: &mut CallReadiness,
    ask: bool,
) -> Option<ToolResult> {
    if let Some(levels) = engine.lineage_over(project_path) {
        return Some(ToolResult::text(json!({"message": lineage_guidance(project_path, levels)}).to_string()));
    }
    let builder = engine.builder.as_deref()?;
    if let Some(root) = cli_index_root {
        ensure_cli_root(engine, builder, root, anchor, folder);
        return None;
    }
    let server_folder = ::server_core::anchor::server_data_folder();
    let server_folder = server_folder.as_deref();
    let selected = engine.projects.select_built_root(project_path, true, server_folder);
    let selected = selected.as_deref();
    if selected.is_some_and(|root| index_root_admission(anchor, root).is_some()) {
        return None;
    }
    if needs_builder_ensure(engine, builder, project_path, selected, folder) {
        let building_gate = |root: &Path, names_place: bool| {
            let place = ask.then(|| queued_place_of(builder, root, folder)).flatten();
            *readiness = CallReadiness::Building(root.to_owned());
            match place.filter(|_| names_place) {
                Some(place) => queued_building_note(root, &place),
                None => building_note(root),
            }
        };
        if let Some(note) = ensure_and_remember(engine, builder, project_path, &anchor.root, folder, selected, building_gate) {
            return Some(note);
        }
    }
    if engine.projects.select_built_root(project_path, true, server_folder).is_some() {
        return None;
    }
    let guidance = engine.builder_guidance.lock().unwrap_or_else(|e| e.into_inner());
    let unbuilt = guidance.unbuilt_directories.get(project_path)?;
    sensitive_refusal(project_path, &unbuilt.root)
        .or_else(|| Some(ToolResult::text(unbuilt_directory_note(project_path, &unbuilt.root, unbuilt.unsafe_reason.as_deref()))))
}

fn sensitive_refusal(project_path: &Path, root: &Path) -> Option<ToolResult> {
    refuse_sensitive_path(project_path, Some(root), sensitive_directory_refusal).map(|message| error_result(&message))
}

fn ensure_cli_root(engine: &Engine, builder: &dyn ProjectBuilder, root: &Path, anchor: &RepoAnchor, folder: Option<&str>) {
    if index_root_admission(anchor, root).is_none() && needs_builder_ensure(engine, builder, root, Some(root), folder) {
        builder.ensure_in(root, &anchor.root, folder);
    }
}

fn ensure_and_remember(
    engine: &Engine,
    builder: &dyn ProjectBuilder,
    project_path: &Path,
    anchor_root: &Path,
    folder: Option<&str>,
    selected: Option<&Path>,
    building_gate: impl FnOnce(&Path, bool) -> String,
) -> Option<ToolResult> {
    let server_folder = ::server_core::anchor::server_data_folder();
    let server_folder = server_folder.as_deref();
    let replacing = selected.is_some_and(|root| {
        ::store::Store::needs_rebuild(&folder_database_path(root, folder, server_folder))
    });
    let git_root = match builder.ensure_in(project_path, anchor_root, folder) {
        ProjectEnsureOutcome::Building { root } => {
            let lock = ::builder::read_writer_lock_in(&root, folder, REBUILD_LOCK_FILE);
            if replacing || lock.as_ref().is_some_and(|lock| lock.mode == "cold-build") {
                return Some(ToolResult::text(building_gate(&root, false)));
            }
            if engine.projects.select_built_root(project_path, true, server_folder).is_some_and(|selected| canonical_path(&selected) == canonical_path(&root))
                || lock.is_some_and(|lock| lock.mode == "rebuild")
            {
                return None;
            }
            return Some(ToolResult::text(building_gate(&root, false)));
        }
        ProjectEnsureOutcome::OverCeiling { root, levels } => {
            return Some(ToolResult::text(json!({"message": lineage_guidance(&root, levels)}).to_string()));
        }
        ProjectEnsureOutcome::None { unbuilt: Some(unbuilt) } => {
            let mut guidance = engine.builder_guidance.lock().unwrap_or_else(|e| e.into_inner());
            insert_bounded(&mut guidance.unbuilt_directories, project_path.to_path_buf(), unbuilt);
            return None;
        }
        ProjectEnsureOutcome::None { unbuilt: None } => git_root_by_stat(project_path),
        ProjectEnsureOutcome::Ready { .. } => None,
    };
    engine.builder_guidance.lock().unwrap_or_else(|e| e.into_inner()).unbuilt_directories.remove(project_path);
    git_root
        .filter(|_| engine.projects.select_built_root(project_path, true, server_folder).is_none())
        .map(|root| sensitive_refusal(project_path, &root).unwrap_or_else(|| ToolResult::text(building_gate(&root, true))))
}
