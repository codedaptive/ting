use super::{checkpoint_args::CheckpointArgs, format_checkpoint_json::format_checkpoint_json};
use ::store::StateRead;
use ::tool_support::checkpoint::{format_checkpoint_text, AnswerCheckpoint};
use ::tool_support::completeness::{
    completeness_line, index_state_line, state_completeness_waiting, unsettled_json_waiting, unsettled_text_waiting,
};
use std::io::Write;

/// The fork's `EXIT_NOT_FRESH`: files still pending, or the count unknown.
const EXIT_NOT_FRESH: i32 = 3;

pub(crate) fn print_checkpoint(
    read: &StateRead<AnswerCheckpoint>,
    waiting: usize,
    args: &CheckpointArgs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    let (cp, states) = match read {
        StateRead::Read { value, states } => (value, states),
        StateRead::Unsettled { states } => {
            let text = if args.json {
                unsettled_json_waiting(states, waiting)
            } else {
                unsettled_text_waiting(states, waiting)
            };
            writeln!(out, "{text}").map_err(|error| error.to_string())?;
            return Ok(EXIT_NOT_FRESH);
        }
    };
    let text = format_checkpoint_text(cp);
    let written = if args.json {
        writeln!(out, "{}", format_checkpoint_json(cp, states, waiting)).and_then(|()| match text.lines().nth(1) {
            Some(note) if args.fresh && !cp.fresh => writeln!(err, "{note}"),
            _ => Ok(()),
        })
    } else {
        let completeness = state_completeness_waiting(states, waiting)
            .map(|c| format!("{}\n", completeness_line(&c)))
            .unwrap_or_default();
        writeln!(out, "{text}\n{completeness}{}", index_state_line(states))
    };
    written.map_err(|error| error.to_string())?;
    Ok(if cp.fresh { 0 } else { EXIT_NOT_FRESH })
}
