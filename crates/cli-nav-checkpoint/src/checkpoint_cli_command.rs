//! `CheckpointCliCommand`: the `checkpoint` command answered in the machine server (server spec rules 39 and 40).

use cli_nav_snapshot::{CheckpointArgs, print_checkpoint};
use super::failed::failed;
use cli_nav_fresh::{fresh_checkpoint, resolve_fresh_settle_timeout_ms, settle_fresh_sync};
use super::parse_checkpoint_args::parse_checkpoint_args;
use cli_nav_support::warn_rebuild_in_progress;
use ::cli_support::{GlyphChoice, Glyphs, ASCII_GLYPHS};
use ::repo_state::Vcs;
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, FreshSyncError};
use ::shared::git::default_vcs;
use ::store::StateRead;
use ::tool_support::checkpoint::{
    measure_pending, read_checkpoint, resolve_fresh_timeout_ms, AnswerCheckpoint, READ_ONLY_SYNC_ERROR,
};
use ::tool_support::project::{with_indexed_project, IndexedProject};
use std::io::Write;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

/// The receiver of a `--fresh` sync still running at the bound, when one is.
type Settled = Option<Receiver<Result<usize, FreshSyncError>>>;

/// The `checkpoint` command's `CliCommand`, registered under `checkpoint`.
pub struct CheckpointCliCommand;

impl CliCommand for CheckpointCliCommand {
    /// What `checkpoint_command` prints for the request's words, computed on the index at the call's `index_root`,
    /// opened through the server's table in the request's data folder (`folder`, its raw `CCTING_DIR`): the warning of a rebuild in progress (read in the request's data folder), then the checkpoint with its index
    /// state (`print_checkpoint`).
    /// `--fresh` first has `call.fresh_sync` hold the root, then syncs through it (`fresh_checkpoint`), bounded by the request's
    /// CCTING_FRESH_TIMEOUT_MS; a server with no builder (no fresh-sync handle), or a sync that fails, is the command's failure line,
    /// exit 1. A sync still running at that bound is waited for after the checkpoint is printed, up to the
    /// request's CCTING_FRESH_SETTLE_TIMEOUT_MS (10 minutes by default, at most 1 hour), so the answer waits
    /// too; past it, one stderr line says the sync keeps running in the index builder. Glyphs are the request's.
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit_code = answer_checkpoint(call, &mut out, &mut err);
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr: String::from_utf8_lossy(&err).into_owned(),
            exit_code,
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

/// The rebuild warning, then the checkpoint, read now or after the `--fresh` wait, with the index state it was read
/// from (`checkpoint_read`), printed; then, when a sync is still running at the `--fresh` bound, the wait for it up to
/// the request's CCTING_FRESH_SETTLE_TIMEOUT_MS (`settle_fresh_sync`). A store error reading the state is the
/// command's failure.
fn print_answer(
    call: &CliCommandCall<'_>,
    project: &IndexedProject,
    args: &CheckpointArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let root = &call.index_root;
    if let Err(message) = warn_rebuild_in_progress(root, call.request.folder.as_deref(), glyphs, err) {
        return failed(glyphs, err, &message);
    }
    let (read, settled) = match checkpoint_read(call, project, args.fresh) {
        Ok(read) => read,
        Err(why) => return failed(glyphs, err, &why),
    };
    let code = print_checkpoint(&read, args, out, err).unwrap_or_else(|message| failed(glyphs, err, &message));
    if let Some(settled) = settled {
        let cap = resolve_fresh_settle_timeout_ms(call.request.env.get("CCTING_FRESH_SETTLE_TIMEOUT_MS").map(String::as_str));
        settle_fresh_sync(settled, cap, err);
    }
    code
}

mod read;
use read::{checkpoint_read};
