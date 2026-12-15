//! `write_grep_answer`: a grep answer read in one state of the index to the streams and the exit code (fork
//! grep-command.ts `runGrepCommand`, the result and its catch, plus the lines of SPEC-ting-server rules 53, 54 and 56).

use ::cli_support_requests::write_partial_index_sign;
use graph_data::StateRead;
use ::graph_data::LayerState;
use ::tool_grep_render::{format_grep_result, grep_result_json, zero_hit_note};
use ::tool_grep_index::result::GrepResult;
use tool_support_completeness::completeness_line;
use tool_support_state::{index_state_line, stale_file_lines, state_completeness, unsettled_completeness};
use ::tool_support_answers::{one_state_json, OneStateAnswer};
use ::tool_support_hits::GrepError;
use std::io::Write;

/// The answer of `read`, the search run in one state of the index, with `stale` the used files that differ on disk.
/// Hits: the formatted result on `out`, a blank line, the completeness line when the index the state read shows is
/// incomplete or unrecorded (`incomplete-index` alone; never `Complete.`), a `Stale:` line per stale file, then the
/// `Index:` lines of the state read. Zero hits: the note on `err`, a blank line, then the same lines; `out` empty.
/// `--json`: the result as JSON on `out`, zero hits included, with `completeness` (only from such an index),
/// `indexState` and (when any) `staleFiles` as its last members, in that order (SPEC-ting-server rules 53 and
/// 56). An unsettled
/// read (every try saw a write) is cut short: the `cut-short` completeness line, with `incomplete-index` added from
/// the last states seen when a layer is not complete, and the last `Index:` lines, or in JSON (`unsettled_json`) an
/// object of the `cut-short` `completeness` alone and `indexState`. Each is exit 0, and when `partial` carries the
/// partial-index sign after the whole answer through `write_partial_index_sign`: the JSON's on `err`, the hits' and the unsettled
/// text's on `out`, the note's on `err`. An error is one `✗` line on `err`, exit 1, with no lines and no sign. A failed
/// write is not reported: the exit code says how the search went.
pub fn write_grep_answer(
    read: StateRead<Result<GrepResult, GrepError>>,
    stale: &[String],
    pattern: &str,
    json: bool,
    partial: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let (text, on_err) = match read {
        StateRead::Read {
            value: Err(error), ..
        } => {
            let _ = writeln!(err, "✗ {}", error_text(error, pattern));
            return 1;
        }
        StateRead::Read {
            value: Ok(result),
            states,
        } if json => {
            // `one_state_json` gives the rule 56 completeness (`incomplete-index` alone) to an answer that has none.
            let body = grep_result_json(&result);
            let answer = OneStateAnswer::Answer {
                body,
                tail: String::new(),
                completeness: None,
                used: Vec::new(),
            };
            (
                json_text(
                    StateRead::Read {
                        value: answer,
                        states,
                    },
                    stale,
                ),
                false,
            )
        }
        StateRead::Read {
            value: Ok(result),
            states,
        } if result.total_hits == 0 => (
            format!(
                "{}\n\n{}",
                zero_hit_note(&result),
                state_lines(stale, &states)
            ),
            true,
        ),
        StateRead::Read {
            value: Ok(result),
            states,
        } => (
            format!(
                "{}\n{}",
                format_grep_result(&result),
                state_lines(stale, &states)
            ),
            false,
        ),
        StateRead::Unsettled { states } if json => {
            (json_text(StateRead::Unsettled { states }, stale), false)
        }
        StateRead::Unsettled { states } => {
            let mut completeness = unsettled_completeness();
            completeness.add_state(&states, &[]);
            (
                format!("{}\n{}\n", completeness_line(&completeness), index_state_line(&states)),
                false,
            )
        }
    };
    if on_err {
        let _ = err.write_all(text.as_bytes());
        if partial {
            // The note's stream is `err`, so it is the writer's answer stream; text mode never writes the
            // writer's own `err`.
            let _ = write_partial_index_sign(&text, false, err, &mut std::io::sink());
        }
        return 0;
    }
    let _ = out.write_all(text.as_bytes());
    if partial {
        let _ = write_partial_index_sign(&text, json, out, err);
    }
    0
}

/// The completeness line of `states` (none from a complete index), the `Stale:` lines of `stale` (none when it is
/// empty) and the `Index:` lines of `states`, each ending in "\n".
fn state_lines(stale: &[String], states: &[LayerState]) -> String {
    let line = state_completeness(states)
        .map(|c| format!("{}\n", completeness_line(&c)))
        .unwrap_or_default();
    let stale_lines = match stale {
        [] => String::new(),
        _ => format!("{}\n", stale_file_lines(stale)),
    };
    format!("{line}{stale_lines}{}\n", index_state_line(states))
}

/// The one-state JSON answer of `read` (`one_state_json`) as one document ending in "\n".
fn json_text(read: StateRead<OneStateAnswer>, stale: &[String]) -> String {
    let texts: String = one_state_json(read, stale)
        .content
        .into_iter()
        .map(|item| item.text)
        .collect();
    format!("{texts}\n")
}

/// The message after `✗`: a bad pattern names it, a failed search says so, the others print as they are.
fn error_text(error: GrepError, pattern: &str) -> String {
    match error {
        GrepError::Pattern(message) => format!("invalid pattern \"{pattern}\": {message}"),
        GrepError::Failed(message) => format!("grep failed: {message}"),
        other => other.to_string(),
    }
}
