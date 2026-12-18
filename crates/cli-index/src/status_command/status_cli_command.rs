use super::status_asks_for_json::status_asks_for_json;
use super::parse_status_args::parse_status_args;
use super::render_layer_build::render_layer_build;
use super::render_pending_index::render_pending_index;
use super::render_index_sync::render_index_sync;
use ::server_core::protocol::{is_older_format, LayerState, QueuePlace};
use ::store::location::is_initialized_in;
use super::read_deferred_parts::read_deferred_parts;
use super::status_part::StatusPart;
use super::render_status_json::render_status_json;
use super::render_status_text::render_status_text;
use super::status_facts::StatusFacts;
use super::with_build_facts::with_build_facts;
use ::cli_support::{GlyphChoice, Glyphs, ASCII_GLYPHS};
use ::extract_base::EXTRACTION_VERSION;
use ::host_lock::writer::{is_rebuild_in_progress_at_path, read_index_identity_at_database, REBUILD_LOCK_FILE};
use ::index::read_index_build_facts;
use super::render_unread_index::render_unread_index;
use ::server_core::deadline::spawn_read;
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest};
use ::store::location::{database_path_in, index_dir_in};
use ::store::{StateRead, StoreError, WAL_HEAL_THRESHOLD_BYTES};
use ::tool_support::completeness::{unsettled_json, unsettled_text};
use ::tool_support::project::{stat_index, with_indexed_project, IndexedProject};
use std::io::{self, Write};
use std::path::Path;

#[derive(Default)]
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

enum OpenFailure {
    Building,
    Fenced,
    Error(String),
}

fn report(call: &CliCommandCall<'_>, json: bool, g: &Glyphs, out: &mut Vec<u8>) -> Result<(), String> {
    let root = &call.index_root;
    let folder = call.request.folder.as_deref();
    let place = call.queue_place.as_ref();
    let mut pending = |layer| {
        render_pending_index(root, &index_dir_in(root, folder), layer, json, g, out).map_err(|e| e.to_string())
    };
    if call.projects.is_fenced_in(root, folder) {
        return pending(None);
    }
    if is_older_format(call.layer_state.as_ref(), place) {
        return pending(Some((&LayerState::OlderFormat, None)));
    }
    let layer = call.layer_state.as_ref().filter(|state| {
        matches!(state, LayerState::Queued | LayerState::Running | LayerState::Failed { .. })
    });
    let projects = call.projects.clone();
    let path = root.clone();
    let name = call.request.folder.clone();
    let building = layer.is_some();
    let metadata = spawn_read(move || {
        let folder = name.as_deref();
        if building && !is_initialized_in(&path, folder) {
            return Err(OpenFailure::Building);
        }
        let handle = match projects.peek_in(&path, folder) {
            Ok(Some(handle)) => handle,
            Ok(None) => return Err(OpenFailure::Fenced),
            Err(_) if building => return Err(OpenFailure::Building),
            Err(error) => return Err(OpenFailure::Error(error)),
        };
        let read = with_indexed_project(handle.as_ref(), |project| read_facts(project, &path, folder))
            .ok_or_else(|| format!("the project at {} is not an indexed project", path.display()))
            .and_then(|read| read)
            .map_err(OpenFailure::Error)?;
        Ok((handle, read))
    });
    let (handle, mut read) = match call.deadline.wait_for(&metadata) {
        Some(Ok(opened)) => opened,
        Some(Err(OpenFailure::Fenced)) => return pending(None),
        Some(Err(OpenFailure::Error(error))) => return Err(error),
        Some(Err(OpenFailure::Building)) => return pending(layer.map(|state| (state, place))),
        None => return render_unread_index(root, &index_dir_in(root, folder), &call.not_read_in_time, json, g, out)
            .map_err(|e| e.to_string()),
    };
    if let StateRead::Read { value, .. } = &mut read {
        read_deferred_parts(call, handle, value)?;
    }
    let syncing = call.layer_state.is_none() && matches!(place, Some(QueuePlace::Queued { .. } | QueuePlace::Running));
    write_answer(read, syncing, json, g, out).map_err(|e| e.to_string())?;
    match (&call.layer_state, place) {
        (Some(state), _) if !call.not_read_in_time.contains(&StatusPart::LayerBuild.json_keys()[0]) => render_layer_build(state, place, json, g, out),
        (None, Some(place)) if !call.not_read_in_time.contains(&StatusPart::IndexSync.json_keys()[0]) => render_index_sync(place, json, g, out),
        _ => Ok(()),
    }.map_err(|e| e.to_string())
}

fn read_facts(
    project: &IndexedProject,
    project_path: &Path,
    folder: Option<&str>,
) -> Result<StateRead<StatusFacts>, String> {
    let index_path = index_dir_in(project_path, folder);
    let read = |project: &IndexedProject| -> Result<StatusFacts, StoreError> {
        let store = project.graph().store();
        let facts = StatusFacts {
            index_path: index_path.clone(),
            db_bytes: stat_index(project.db_path()).db_bytes,
            wal_bytes: store.wal_size_bytes(),
            wal_heal_threshold: *WAL_HEAL_THRESHOLD_BYTES,
            search_sidecar: matches!(project.search().as_deref(), Ok(Some(_))),
            rebuild_in_progress: is_rebuild_in_progress_at_path(
                project_path,
                &index_path.join(REBUILD_LOCK_FILE),
                folder,
                || read_index_identity_at_database(&database_path_in(project_path, folder)),
            ),
            current_extraction_version: EXTRACTION_VERSION,
            version: env!("CARGO_PKG_VERSION").to_string(),
            project_path: project_path.to_path_buf(),
            ..Default::default()
        };
        Ok(with_build_facts(facts, read_index_build_facts(store)?, store.last_indexed_at()?))
    };
    project.graph().store().read_one_state(|_| read(project)).map_err(|e| e.to_string())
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
