//! Rule 46 on one answer: each reason it may be missing edges is one of the closed list, in its words.
use regex::Regex;

use super::{completeness_line_details, completeness_stream, reason_kind_of, stdout_json, DoneAnswer};
use crate::done::{RuleOutcome, RuleVerdict};

/// Where the words of each reason are written.
const WORDS_OWNER: &str = "tools crates/tool-support/src/completeness/reason_details.rs:15";
const KIND_OWNER: &str = "tools crates/tool-support/src/completeness/completeness_json.rs:10";

const CUT_SHAPES: &str = r"^(- … \+[0-9]+ more; pass limit: ((100|[1-9][0-9]?) to show all|100 for the most \(the CLI --limit (10[1-9]|1[1-9][0-9]|[2-9][0-9][0-9]|[1-9][0-9][0-9][0-9]+) shows all\))\.|> Showing [0-9.]+ of [0-9]+ (callers|callees); pass limit: ((100|[1-9][0-9]?) to show all|100 for the most \(the CLI --limit (10[1-9]|1[1-9][0-9]|[2-9][0-9][0-9]|[1-9][0-9][0-9][0-9]+) shows all\))\.|Showing [0-9]+ of [0-9]+ (callers|callees); pass --limit [0-9]+ to show all\.)$";

/// One reason as the answer gives it: its JSON `kind` (None in text, which prints only the words) and its words.
type Reason = (Option<String>, String);

/// Rule 46's verdict on `answer`, or None when it gives no completeness to judge (rule 45's verdict says so) and was
/// not cut short. Each reason must be the words `reason_kind_of` knows, with what they apply to, and in JSON its
/// `kind` must be the kind of those words, so every kind is in the closed list. An answer cut short (a JSON object with
/// `"truncated": true`, or a text answer with a cut line, `cut_line`) must give the `cut-short` reason; when it does
/// not (and no reason is wrong), a text answer's verdict line is the cut line's.
pub fn judge_reasons(answer: &DoneAnswer) -> Option<RuleVerdict> {
    let json = stdout_json(answer);
    let (reasons, line, cut) = match &json {
        Some(value) => (json_reasons(&value["completeness"]), None, (value["truncated"] == true).then_some(None)),
        None => {
            let (reasons, line) = text_reasons(answer);
            (reasons, line, cut_line(answer).map(Some))
        }
    };
    if reasons.is_none() && cut.is_none() {
        return None;
    }
    let reasons = reasons.unwrap_or_default();
    let bad = reasons.iter().find(|(kind, words)| match kind {
        Some(kind) => reason_kind_of(words) != Some(kind.as_str()),
        None => reason_kind_of(words).is_none(),
    });
    let given_cut = reasons.iter().any(|(_, words)| reason_kind_of(words) == Some("cut-short"));
    let (outcome, owner, line) = match (bad, cut) {
        (Some((Some(kind), words)), _) => (RuleOutcome::Fail(format!("reason {kind}: `{words}` is not its kind's words")), KIND_OWNER, line),
        (Some((None, words)), _) => (RuleOutcome::Fail(format!("`{words}` is no rule 46 reason with what it applies to")), WORDS_OWNER, line),
        (None, Some(at)) if !given_cut => (RuleOutcome::Fail("cut short, but no cut-short reason".into()), cut_owner(answer, at.is_some()), at),
        (None, _) => (RuleOutcome::Pass, WORDS_OWNER, line),
    };
    Some(RuleVerdict { rule: 46, answer: answer.id.clone(), line, outcome, owner: owner.to_string() })
}

/// The reasons of a JSON completeness object; None when it has no `reasons` list.
fn json_reasons(completeness: &serde_json::Value) -> Option<Vec<Reason>> {
    let reasons = completeness["reasons"].as_array()?;
    let text = |value: &serde_json::Value| value.as_str().unwrap_or_default().to_string();
    Some(reasons.iter().map(|r| (r["kind"].as_str().map(str::to_string), text(&r["detail"]))).collect())
}

/// The reasons of the answer's first text completeness line, with its raw line number; None when it has none.
fn text_reasons(answer: &DoneAnswer) -> (Option<Vec<Reason>>, Option<usize>) {
    let (lines, offset) = completeness_stream(answer);
    lines
        .iter()
        .enumerate()
        .find_map(|(index, line)| {
            let details = completeness_line_details(line)?;
            let reasons = details.into_iter().map(|words| (None, words.to_string())).collect();
            Some((Some(reasons), Some(offset + index + 1)))
        })
        .unwrap_or((None, None))
}

fn cut_line(answer: &DoneAnswer) -> Option<usize> {
    let colour = Regex::new(r"\x1b\[[0-9;]*m").ok()?;
    let shape = Regex::new(CUT_SHAPES).ok()?;
    let (lines, offset) = completeness_stream(answer);
    let at = lines.iter().position(|line| shape.is_match(colour.replace_all(line, "").trim()))?;
    Some(offset + at + 1)
}

fn cut_owner(answer: &DoneAnswer, text_cut: bool) -> &'static str {
    match (answer.tool.as_str(), answer.cli, text_cut) {
        ("impact", _, _) => "tools crates/tool-nav/src/handlers/impact/impact_completeness.rs:24",
        (_, true, true) => "server crates/cli-nav/src/nav_commands/graph/print_graph_text.rs:144",
        ("callers", true, false) => "server crates/cli-nav/src/nav_commands/graph/callers_answer.rs:98",
        ("callers", false, _) => "tools crates/tool-support/src/handlers/symbols/neighbour_parts.rs:87",
        ("callees", false, _) => "tools crates/tool-support/src/handlers/symbols/neighbour_parts.rs:86",
        _ => "tools crates/tool-support/src/completeness/reason_details.rs:26",
    }
}
