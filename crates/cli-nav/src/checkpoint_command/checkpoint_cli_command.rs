use super::checkpoint_asks_for_json::checkpoint_asks_for_json;
use super::{
    checkpoint_args::CheckpointArgs, failed::failed, fresh_checkpoint::fresh_checkpoint,
    parse_checkpoint_args::parse_checkpoint_args, print_checkpoint::print_checkpoint,
    resolve_fresh_settle_timeout_ms::resolve_fresh_settle_timeout_ms, settle_fresh_sync::settle_fresh_sync,
};
use crate::nav_commands::support::warn_rebuild_in_progress;
use ::cli_support::{write_building_answer, GlyphChoice, Glyphs, ASCII_GLYPHS};
use ::repo_state::Vcs;
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest, FreshSyncError, QueuePlace, QueuedPlace};
use ::shared::git::default_vcs;
use ::store::StateRead;
use ::tool_support::checkpoint::{
    measure_pending, read_checkpoint, resolve_fresh_timeout_ms, AnswerCheckpoint, READ_ONLY_SYNC_ERROR,
};
use ::tool_support::completeness::read_one_state_counted;
use ::tool_support::project::{with_indexed_project, IndexedProject};
use std::io::Write;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

/// The receiver of a `--fresh` sync still running at the bound, when one is.
type Settled = Option<Receiver<Result<usize, FreshSyncError>>>;

/// The `checkpoint` command's `CliCommand`, registered under `checkpoint`.
pub struct CheckpointCliCommand;

impl CliCommand for CheckpointCliCommand {
    fn asks_for_json(&self, request: &CliCommandRequest) -> bool {
        checkpoint_asks_for_json(&request.args)
    }

    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit_code = answer_checkpoint(call, &mut out, &mut err);
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr: String::from_utf8_lossy(&err).into_owned(),
            exit_code,
            ..Default::default()
        }
    }
}

/// Reads the request's glyphs and words, opens its index root in its data folder and prints the answer; the exit code.
fn answer_checkpoint(call: &CliCommandCall<'_>, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let request = call.request;
    let glyphs = match serde_json::from_value::<GlyphChoice>(request.glyphs.clone()) {
        Ok(choice) => choice.glyphs(),
        Err(error) => return failed(&ASCII_GLYPHS, err, &format!("invalid glyphs: {error}")),
    };
    let args = match parse_checkpoint_args(&request.args) {
        Ok(args) => args,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
    };
    let handle = match call.projects.open_in(&call.index_root, request.folder.as_deref()) {
        Ok(handle) => handle,
        Err(message) => return failed(&glyphs, err, &message),
    };
    with_indexed_project(handle.as_ref(), |project| print_answer(call, project, &args, &glyphs, out, err))
        .unwrap_or_else(|| {
            let message = format!("the project at {} is not an indexed project", call.index_root.display());
            failed(&glyphs, err, &message)
        })
}

fn print_answer(
    call: &CliCommandCall<'_>,
    project: &IndexedProject,
    args: &CheckpointArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    if let Err(message) = warn_rebuild_in_progress(call.rebuild_in_progress, glyphs, err) {
        return failed(glyphs, err, &message);
    }
    let (read, waiting, settled) = match checkpoint_read(call, project, args.fresh) {
        Ok(read) => read,
        Err(why) => {
            let place = match call.fresh_sync.as_deref().and_then(|sync| sync.queued_place()) {
                Some(QueuePlace::Queued { jobs_ahead, cold_builds_ahead }) => {
                    Some(QueuedPlace { jobs_ahead, cold_builds_ahead })
                }
                Some(QueuePlace::Running) => None,
                _ => return failed(glyphs, err, &why),
            };
            return write_building_answer(&call.index_root, place, args.json, out).unwrap_or(1);
        }
    };
    let code = print_checkpoint(&read, waiting, args, out, err)
        .unwrap_or_else(|message| failed(glyphs, err, &message));
    if let Some(settled) = settled {
        let cap = resolve_fresh_settle_timeout_ms(call.request.env.get("CCTING_FRESH_SETTLE_TIMEOUT_MS").map(String::as_str));
        settle_fresh_sync(settled, cap, err);
    }
    code
}

fn checkpoint_read(
    call: &CliCommandCall<'_>,
    project: &IndexedProject,
    fresh: bool,
) -> Result<(StateRead<AnswerCheckpoint>, usize, Settled), String> {
    let vcs = default_vcs();
    if fresh {
        let (checkpoint, settled) = waited_checkpoint(call, project, &vcs)?;
        let (read, waiting) = read_one_state_counted(project.graph().store(), |_| Ok(())).map_err(|error| error.to_string())?;
        let read = match read {
            StateRead::Read { states, .. } => StateRead::Read { value: checkpoint, states },
            StateRead::Unsettled { states } => StateRead::Unsettled { states },
        };
        return Ok((read, waiting, settled));
    }
    let (read, waiting) = read_one_state_counted(project.graph().store(), |_| Ok(measure_pending(project))).map_err(|error| error.to_string())?;
    let read = match read {
        StateRead::Read { value: pending, states } => {
            StateRead::Read { value: read_checkpoint(&call.index_root, &vcs, || pending), states }
        }
        StateRead::Unsettled { states } => StateRead::Unsettled { states },
    };
    Ok((read, waiting, None))
}

/// The `--fresh` hold and wait through `call.fresh_sync`, bounded by the request's CCTING_FRESH_TIMEOUT_MS
/// (`fresh_checkpoint`); a call with no fresh-sync handle is `READ_ONLY_SYNC_ERROR`.
fn waited_checkpoint(
    call: &CliCommandCall<'_>,
    project: &IndexedProject,
    vcs: &dyn Vcs,
) -> Result<(AnswerCheckpoint, Settled), String> {
    let fresh_sync = call.fresh_sync.as_deref().ok_or(READ_ONLY_SYNC_ERROR)?;
    let timeout = resolve_fresh_timeout_ms(call.request.env.get("CCTING_FRESH_TIMEOUT_MS").map(String::as_str));
    let started = Instant::now();
    fresh_checkpoint(
        &call.index_root,
        vcs,
        &mut || measure_pending(project),
        fresh_sync,
        timeout,
        &|| u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        &mut |ms| std::thread::sleep(Duration::from_millis(ms)),
    )
}
