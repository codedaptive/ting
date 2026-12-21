use super::open_failure::OpenFailure;
use super::finish_report::finish_report;
use super::report_stale_layer::report_stale_layer;
use super::read_facts::read_facts;
use super::status_fault::status_fault;
use ::host_lock::fault_log::FaultLog;
use ::index::{IndexBuildFacts, IndexState};
use super::status_asks_for_json::status_asks_for_json;
use super::parse_status_args::parse_status_args;
use super::render_pending_index::render_pending_index;
use ::server_core::protocol::{is_older_format, LayerState};
use ::store::location::is_initialized_in;
use super::status_part::StatusPart;
use ::cli_support::{GlyphChoice, Glyphs, ASCII_GLYPHS};
use super::render_unread_index::render_unread_index;
use ::server_core::deadline::spawn_read;
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest};
use ::store::location::index_dir_in;
use ::server_core::projects::{project_as_any, StatusProject};
use std::io::Write;
use std::sync::Arc;
use super::status_metadata_read::StatusMetadataRead;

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
        self.answer_with_fault_log(call, None)
    }

    fn answer_with_fault_log(&self, call: &CliCommandCall<'_>, log: Option<&dyn FaultLog>) -> CliCommandAnswer {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit_code = answer_status(call, log, &mut out, &mut err);
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr: String::from_utf8_lossy(&err).into_owned(),
            exit_code,
            ..Default::default()
        }
    }
}

fn answer_status(call: &CliCommandCall<'_>, log: Option<&dyn FaultLog>, out: &mut Vec<u8>, err: &mut dyn Write) -> i32 {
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
    match report(call, call.projects.clone(), args.json, &g, out) {
        Ok(parts) => {
            if let Some(log) = log {
                status_fault(&parts, &call.not_read_in_time, &call.index_root, call.deadline.elapsed(), log);
            }
            0
        }
        Err(message) => failed(&g, err, &message),
    }
}

pub(super) fn report(
    call: &CliCommandCall<'_>,
    metadata: Arc<dyn StatusMetadataRead>,
    json: bool,
    g: &Glyphs,
    out: &mut Vec<u8>,
) -> Result<Vec<StatusPart>, String> {
    let root = &call.index_root;
    let folder = call.request.folder.as_deref();
    let place = call.queue_place.as_ref();
    let mut pending = |layer| {
        render_pending_index(root, &index_dir_in(root, folder), layer, json, g, out).map(|_| Vec::new()).map_err(|e| e.to_string())
    };
    if call.projects.is_fenced_in(root, folder) {
        return pending(None);
    }
    if is_older_format(call.layer_state.as_ref(), place) {
        return pending(Some((&LayerState::OlderFormat, None)));
    }
    let layer = call.layer_state.as_ref().filter(|state| {
        matches!(state, LayerState::Queued | LayerState::Waiting { .. } | LayerState::Running | LayerState::Failed { .. })
    });
    let meta_path = root.clone();
    let meta_folder = call.request.folder.clone();
    let index_facts = spawn_read(move || metadata.read_build_facts(&meta_path, meta_folder.as_deref()));
    let projects = call.projects.clone();
    let path = root.clone();
    let name = call.request.folder.clone();
    let building = layer.is_some();
    let project = spawn_read(move || {
        let folder = name.as_deref();
        if building && !is_initialized_in(&path, folder) {
            return Err(OpenFailure::Building);
        }
        let handle = match projects.open_status_in(&path, folder) {
            Ok(Some(handle)) => handle,
            Ok(None) => return Err(OpenFailure::Fenced),
            Err(_) if building => return Err(OpenFailure::Building),
            Err(error) => return Err(OpenFailure::Error(error)),
        };
        let read = project_as_any(handle.as_ref()).downcast_ref::<StatusProject>()
            .ok_or_else(|| format!("the project at {} is not an indexed project", path.display()))
            .map_err(OpenFailure::Error)
            .and_then(|project| read_facts(project, &path, folder))?;
        Ok((handle, read))
    });
    let (handle, read) = match call.deadline.wait_for(&project) {
        Some(Ok(opened)) => opened,
        Some(Err(OpenFailure::Fenced)) => return pending(None),
        Some(Err(OpenFailure::Error(error))) => return Err(error),
        Some(Err(OpenFailure::Building)) => return pending(layer.map(|state| (state, place))),
        Some(Err(OpenFailure::StaleLayer(guidance))) => {
            let facts = call.deadline.wait_for(&index_facts).flatten();
            return report_stale_layer(call, facts.as_ref(), guidance, json, g, out);
        }
        None => {
            let facts = call.deadline.wait_for(&index_facts).flatten().map(|facts| {
                match (&call.layer_state, facts.state) {
                    (Some(_), Some(IndexState::Complete)) => IndexBuildFacts { state: None, ..facts },
                    _ => facts,
                }
            });
            render_unread_index(root, &index_dir_in(root, folder), facts.as_ref(), &call.not_read_in_time, json, g, out)
                .map_err(|e| e.to_string())?;
            return Ok(vec![if facts.is_some() { StatusPart::Counts } else { StatusPart::Index }]);
        }
    };
    finish_report(call, handle, read, json, g, out)
}

fn failed(g: &Glyphs, err: &mut dyn Write, message: &str) -> i32 {
    let _ = writeln!(err, "{} Failed to get status: {message}", g.colors.paint(g.colors.red, g.err));
    1
}
