use super::report_unread::report_unread;
use super::open_failure::OpenFailure;
use super::finish_report::finish_report;
use super::report_stale_layer::report_stale_layer;
use super::spawn_status_open::spawn_status_open;
use super::status_fault::status_fault;
use ::host_lock::fault_log::FaultLog;
use super::status_asks_for_json::status_asks_for_json;
use super::status_facts::StatusFacts;
use super::parse_status_args::parse_status_args;
use super::render_pending_index::render_pending_index;
use ::server_core::protocol::{is_older_format, LayerState};
use super::status_part::StatusPart;
use ::cli_support::{GlyphChoice, Glyphs, ASCII_GLYPHS};
use ::server_core::deadline::spawn_read;
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest};
use ::server_core::anchor::{status_lineage_read_of, status_store_path_of};
use ::shared::git::default_vcs;
use ::store::location::index_dir_in;
use ::store::{StateRead, Store};
use std::io::Write;
use std::sync::{atomic::Ordering, Arc};
use super::status_metadata_read::StatusMetadataRead;

#[derive(Default)]
pub struct StatusCliCommand;

impl CliCommand for StatusCliCommand {
    fn asks_for_json(&self, request: &CliCommandRequest) -> bool {
        status_asks_for_json(&request.args)
    }

    fn exits_zero_with_guidance(&self) -> bool {
        true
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
        return pending(Some((&LayerState::OlderFormat, place)));
    }
    let layer = call.layer_state.as_ref().filter(|state| {
        matches!(state, LayerState::Queued | LayerState::Running | LayerState::Failed { .. })
    });
    let meta_path = root.clone();
    let meta_folder = call.request.folder.clone();
    let index_facts = spawn_read(move || metadata.read_build_facts(&meta_path, meta_folder.as_deref()));
    let lineage = call.status_registry.clone().map(|registry| {
        let root = root.clone();
        let name = call.request.folder.clone();
        spawn_read(move || status_lineage_read_of(&default_vcs(), Some(&registry), &root, name.as_deref()))
    });
    let (project, seen_busy) = spawn_status_open(call, layer.is_some());
    let opened = call.deadline.wait_for(&project);
    let open_busy = match &opened {
        Some(result) => matches!(result, Err(OpenFailure::Busy)),
        None => seen_busy.load(Ordering::Relaxed),
    };
    let store_format = Store::recorded_format(&status_store_path_of(call.status_registry.as_deref(), root, folder));
    let guidance = match opened {
        Some(Ok((handle, StateRead::Read { value, states }))) => {
            let read = StateRead::Read { value: StatusFacts { store_format, ..value }, states };
            return finish_report(call, handle, read, lineage, json, g, out);
        }
        Some(Ok((_, StateRead::Unsettled { states }))) => Some(StateRead::Unsettled { states }),
        Some(Err(OpenFailure::Fenced)) => return pending(None),
        Some(Err(OpenFailure::Error(error))) => return Err(error),
        Some(Err(OpenFailure::Building)) => return pending(layer.map(|state| (state, place))),
        Some(Err(OpenFailure::StaleLayer(guidance))) => Some(guidance),
        Some(Err(OpenFailure::Busy)) | None => None,
    };
    let facts = call.deadline.wait_for(&index_facts);
    match guidance {
        Some(guidance) => report_stale_layer(call, facts, store_format, lineage, guidance, json, g, out),
        None => report_unread(call, facts, store_format, open_busy, lineage, json, g, out),
    }
}

fn failed(g: &Glyphs, err: &mut dyn Write, message: &str) -> i32 {
    let _ = writeln!(err, "{} Failed to get status: {message}", g.colors.paint(g.colors.red, g.err));
    1
}
