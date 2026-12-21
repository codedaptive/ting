use super::grep_cut_line::grep_cut_line;
use ::cli_support::write_partial_index_sign;
use ::store::{LayerState, StateRead};
use ::tool_grep::grep::format::{format_grep_header, format_grep_result, grep_result_json, zero_hit_note};
use ::tool_grep::grep::result::GrepResult;
use ::tool_support::completeness::{
    completeness_line, index_state_line, stale_file_lines, state_completeness,
    unsettled_completeness,
};
use ::tool_support::handlers::{one_state_json, OneStateAnswer};
use ::tool_support::text_search::GrepError;
use std::io::Write;

pub(crate) fn write_grep_answer(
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
            let answer = OneStateAnswer::Answer {
                body: result_json(&result),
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
                text_hits(&result),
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

fn text_hits(result: &GrepResult) -> String {
    let mut text = format_grep_result(result);
    if let Some(line) = grep_cut_line(result) {
        let start = format_grep_header(result).len() + 1;
        if let Some(end) = text[start..].find('\n') {
            text.insert_str(start + end, &format!("\n{line}"));
        }
    }
    text
}

fn result_json(result: &GrepResult) -> String {
    let mut body = grep_result_json(result);
    let truncated = format!(
        "\"truncated\": {{\n    \"files\": {},\n    \"hits\": {}\n  }}",
        result.truncated.files, result.truncated.hits
    );
    if let Some(start) = body.find(&truncated) {
        let all = result.total_hits + result.truncated.hits;
        body.insert_str(start + truncated.len(), &format!(",\n  \"allHits\": {all}"));
    }
    body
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
