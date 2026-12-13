//! Rule 45 on one answer: it says whether it is complete, in its form's shape and place.
use serde_json::Value;

use super::{completeness_line_details, completeness_owner, completeness_stream, stdout_json, DoneAnswer};
use crate::done::{RuleOutcome, RuleVerdict};

/// The index lines a completeness line comes before (SPEC-ting-server rules 45 and 53).
fn is_state_line(line: &str) -> bool {
    line.starts_with("Stale: ") || line.starts_with("Index: ")
}

/// What may follow a completeness line: the index lines, blank lines and the `Checkpoint:` line a `--fresh` or
/// `--checkpoint` form ends with, after its `Index:` lines.
fn may_follow(line: &str) -> bool {
    line.is_empty() || is_state_line(line) || line.starts_with("Checkpoint: ")
}

/// Rule 45's verdict on `answer`. JSON (its stdout is one object): a top-level `completeness` of a bool `complete`
/// and a `reasons` list of `{kind, detail}` strings, `complete` true exactly when `reasons` is empty. Text: exactly one
/// completeness line (`Complete.` or `May be missing edges: ...`), after the entries and notes and before every
/// `Stale:` and `Index:` line, so only those, blank lines and a `Checkpoint:` line follow it. A `--quiet` form: that
/// line on stderr, and stdout holds the entries alone, with no completeness, `Stale:` or `Index:` line.
pub fn judge_completeness(answer: &DoneAnswer) -> RuleVerdict {
    let json = stdout_json(answer);
    let (failure, line) = match &json {
        Some(value) => (object_failure(&value["completeness"]), None),
        None => text_failure(answer),
    };
    RuleVerdict {
        rule: 45,
        answer: answer.id.clone(),
        line,
        outcome: failure.map_or(RuleOutcome::Pass, RuleOutcome::Fail),
        owner: completeness_owner(answer, json.is_some()).to_string(),
    }
}

/// Why `completeness` is not rule 45's object, or None when it is.
fn object_failure(completeness: &Value) -> Option<String> {
    let Some(complete) = completeness["complete"].as_bool() else {
        return Some("no completeness object with a bool `complete`".into());
    };
    let Some(reasons) = completeness["reasons"].as_array() else {
        return Some("completeness has no `reasons` list".into());
    };
    if let Some(bad) = reasons.iter().find(|r| !r["kind"].is_string() || !r["detail"].is_string()) {
        return Some(format!("a reason is not {{kind, detail}} strings: {bad}"));
    }
    (complete != reasons.is_empty())
        .then(|| format!("`complete` is {complete} with {} reasons", reasons.len()))
}

/// Why the text answer's completeness line is missing or misplaced, with the raw line that decides it; None and the
/// completeness line's own raw line when it is in place.
fn text_failure(answer: &DoneAnswer) -> (Option<String>, Option<usize>) {
    if answer.quiet {
        let raw = answer.stdout.iter().position(|l| completeness_line_details(l).is_some() || is_state_line(l));
        if let Some(index) = raw {
            return (Some(format!("--quiet stdout holds `{}`", answer.stdout[index])), Some(index + 1));
        }
    }
    let (lines, offset) = completeness_stream(answer);
    let found: Vec<usize> = (0..lines.len()).filter(|&i| completeness_line_details(&lines[i]).is_some()).collect();
    let at = match found.as_slice() {
        [] => return (Some("no completeness line".into()), None),
        [one] => *one,
        [_, second, ..] => {
            return (Some(format!("{} completeness lines", found.len())), Some(offset + second + 1));
        }
    };
    if let Some(index) = (0..at).find(|&i| is_state_line(&lines[i])) {
        return (Some(format!("`{}` before the completeness line", lines[index])), Some(offset + index + 1));
    }
    if let Some(index) = (at + 1..lines.len()).find(|&i| !may_follow(&lines[i])) {
        return (Some(format!("`{}` after the completeness line", lines[index])), Some(offset + index + 1));
    }
    (None, Some(offset + at + 1))
}
