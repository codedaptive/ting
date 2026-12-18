
use super::status_asks_for_json::status_asks_for_json;
use super::parse_status_args::parse_status_args;
use super::render_layer_build::render_layer_build;
use super::render_pending_index::render_pending_index;
use super::render_index_sync::render_index_sync;
use ::server_core::protocol::{LayerState, QueuePlace};
use ::store::location::is_initialized_in;
use super::read_status_facts::read_status_facts;
use super::render_status_json::render_status_json;
use super::render_status_text::render_status_text;
use super::status_facts::StatusFacts;
use super::with_index_facts::with_index_facts;
use ::cli_support::{GlyphChoice, Glyphs, ASCII_GLYPHS};
use ::extract_base::EXTRACTION_VERSION;
use ::host_lock::writer::{is_rebuild_in_progress_at_path, read_index_identity_at_database, REBUILD_LOCK_FILE};
use ::index::read_index_status_facts;
use ::repo_state::{count_changes_since_index, detect_worktree_index_mismatch, WorktreeIndexMismatch};
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest};
use ::store::location::{database_path_in, index_dir_in};
use ::store::{StateRead, StoreError, WAL_HEAL_THRESHOLD_BYTES};
use ::tool_support::completeness::{unsettled_json, unsettled_text};
use ::tool_support::project::{stat_index, with_indexed_project, IndexedProject};
use ::watcher::project_scan_config_in;
use std::io::{self, Write};
use std::path::Path;

pub struct StatusCliCommand;

impl CliCommand for StatusCliCommand {
    fn asks_for_json(&self, request: &CliCommandRequest) -> bool {
        status_asks_for_json(&request.args)
    }

    fn answers_without_builder(&self) -> bool {
        true
    }

    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit_code = answer_status(call, &mut out, &mut err);
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr: String::from_utf8_lossy(&err).into_owned(),
            exit_code,
        }
    }
}

fn answer_status(call: &CliCommandCall<'_>, out: &mut Vec<u8>, err: &mut dyn Write) -> i32 {
    let request = call.request;
    let g = match serde_json::from_value::<GlyphChoice>(request.glyphs.clone()) {
        Ok(choice) => choice.glyphs(),
        Err(error) => return failed(&ASCII_GLYPHS, err, &format!("invalid glyphs: {error}")),
    };
    let args = match parse_status_args(&request.args) {
        Ok(args) => args,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
    };
    match report(call, args.json, &g, out) {
        Ok(()) => 0,
        Err(message) => failed(&g, err, &message),
    }
}

fn report(call: &CliCommandCall<'_>, json: bool, g: &Glyphs, out: &mut Vec<u8>) -> Result<(), String> {
    let root = &call.index_root;
    let folder = call.request.folder.as_deref();
    let place = call.queue_place.as_ref();
    let mut pending = |layer| {
        render_pending_index(root, &index_dir_in(root, folder), layer, json, g, out).map_err(|e| e.to_string())
    };
    let layer = call.layer_state.as_ref().filter(|state| {
        matches!(state, LayerState::Queued | LayerState::Running | LayerState::Failed { .. })
    });
    if layer.is_some() && !call.projects.is_fenced_in(root, folder) && !is_initialized_in(root, folder) {
        return pending(layer.map(|state| (state, place)));
    }
    let handle = match (call.projects.peek_in(root, folder), layer) {
        (Ok(Some(handle)), _) => handle,
        (Ok(None), _) => return pending(None),
        (Err(_), Some(state)) => return pending(Some((state, place))),
        (Err(error), None) => return Err(error),
    };
    let mismatch = detect_worktree_index_mismatch(&default_vcs(), &call.request.start, root);
    let read = with_indexed_project(handle.as_ref(), |project| read_facts(project, root, folder, mismatch))
        .ok_or_else(|| format!("the project at {} is not an indexed project", root.display()))??;
    let syncing = call.layer_state.is_none() && matches!(place, Some(QueuePlace::Queued { .. } | QueuePlace::Running));
    write_answer(read, syncing, json, g, out).map_err(|e| e.to_string())?;
    match (&call.layer_state, place) {
        (Some(state), _) => render_layer_build(state, place, json, g, out),
        (None, Some(place)) => render_index_sync(place, json, g, out),
        _ => Ok(()),
    }.map_err(|e| e.to_string())
}

fn read_facts(
    project: &IndexedProject,
    project_path: &Path,
    folder: Option<&str>,
    mismatch: Option<WorktreeIndexMismatch>,
) -> Result<StateRead<StatusFacts>, String> {
    let index_path = index_dir_in(project_path, folder);
    let scan = project_scan_config_in(project.root(), &index_path.file_name().unwrap_or_default().to_string_lossy());
    let read = |project: &IndexedProject| -> Result<StatusFacts, StoreError> {
        let store = project.graph().store();
        let facts = StatusFacts {
            index_path: index_path.clone(),
            db_bytes: stat_index(project.db_path()).db_bytes,
            wal_bytes: store.wal_size_bytes(),
            wal_heal_threshold: *WAL_HEAL_THRESHOLD_BYTES,
            changes: count_changes_since_index(project.root(), store, &scan)?,
            search_sidecar: matches!(project.search().as_deref(), Ok(Some(_))),
            rebuild_in_progress: is_rebuild_in_progress_at_path(
                project_path,
                &index_path.join(REBUILD_LOCK_FILE),
                folder,
                || read_index_identity_at_database(&database_path_in(project_path, folder)),
            ),
            mismatch: mismatch.clone(),
            current_extraction_version: EXTRACTION_VERSION,
            version: env!("CARGO_PKG_VERSION").to_string(),
            project_path: project_path.to_path_buf(),
            ..Default::default()
        };
        let facts = read_status_facts(store, facts)?;
        Ok(with_index_facts(facts, read_index_status_facts(store, project.root())?))
    };
    project.read_state(read).map_err(|e| e.to_string())
}

fn write_answer(read: StateRead<StatusFacts>, syncing: bool, json: bool, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    match read {
        StateRead::Read { value, states } => {
            let facts = StatusFacts { layer_states: states, ..value };
            if json {
                writeln!(out, "{}", render_status_json(&facts))
            } else {
                render_status_text(&facts, syncing, g, out)
            }
        }
        StateRead::Unsettled { states } if json => writeln!(out, "{}", unsettled_json(&states)),
        StateRead::Unsettled { states } => writeln!(out, "{}", unsettled_text(&states)),
    }
}

fn failed(g: &Glyphs, err: &mut dyn Write, message: &str) -> i32 {
    let _ = writeln!(err, "{} Failed to get status: {message}", g.colors.paint(g.colors.red, g.err));
    1
}
