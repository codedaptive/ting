//! `print_checkpoint`: the `checkpoint` command's output and exit status (fork 4fdda779 cli.ts:340-345,
//! runCheckpointCommand; cli.ts:225-228 writeNotFreshNote), naming the index state it was read from
//! (SPEC-ting-server rules 53, 54 and 56).

use super::checkpoint_args::CheckpointArgs;
use super::format_checkpoint_json::format_checkpoint_json;
use graph_data::StateRead;
use ::tool_support_checkpoint::{format_checkpoint_text, AnswerCheckpoint};
use tool_support_completeness::completeness_line;
use tool_support_state::{index_state_line, state_completeness, unsettled_json, unsettled_text};
use std::io::Write;

/// The fork's `EXIT_NOT_FRESH`: files still pending, or the count unknown.
const EXIT_NOT_FRESH: i32 = 3;

/// The text checkpoint (with its `Note:` line when it has one), the completeness line when the index the state read
/// shows is unfinished or unrecorded (`incomplete-index` alone; never `Complete.`), then its `Index:` lines on `out`,
/// or with `-j` one JSON line (`completeness` from such an index, then `indexState` last) on `out` and, for a `--fresh` that ended not fresh, the `Note:` line alone on `err`.
/// 0 when fresh, else 3. A read that never settled is `unsettled_text` (`unsettled_json` with `-j`) on `out`, exit 3:
/// an index still being written is not fresh. A write error is its text.
pub fn print_checkpoint(
    read: &StateRead<AnswerCheckpoint>,
    args: &CheckpointArgs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    let (cp, states) = match read {
        StateRead::Read { value, states } => (value, states),
        StateRead::Unsettled { states } => {
            let text = if args.json { unsettled_json(states) } else { unsettled_text(states) };
            writeln!(out, "{text}").map_err(|error| error.to_string())?;
            return Ok(EXIT_NOT_FRESH);
        }
    };
    let text = format_checkpoint_text(cp);
    let written = if args.json {
        writeln!(out, "{}", format_checkpoint_json(cp, states)).and_then(|()| match text.lines().nth(1) {
            Some(note) if args.fresh && !cp.fresh => writeln!(err, "{note}"),
            _ => Ok(()),
        })
    } else {
        let completeness =
            state_completeness(states).map(|c| format!("{}\n", completeness_line(&c))).unwrap_or_default();
        writeln!(out, "{text}\n{completeness}{}", index_state_line(states))
    };
    written.map_err(|error| error.to_string())?;
    Ok(if cp.fresh { 0 } else { EXIT_NOT_FRESH })
}
