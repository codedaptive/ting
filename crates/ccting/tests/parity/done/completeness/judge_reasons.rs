use regex::Regex;

use super::{completeness_line_details, completeness_stream, reason_kind_of, DoneAnswer};
use crate::done::{stdout_json, RuleOutcome, RuleVerdict};

const WORDS_OWNER: &str = "tools crates/tool-support/src/completeness/reason_details.rs:7";
const KIND_OWNER: &str = "tools crates/tool-support/src/completeness/completeness_json.rs:10";

const CUT_SHAPES: &str = r"^(- … \+[0-9]+ more; pass limit: ((100|[1-9][0-9]?) to show all|100 for the most \(the CLI --limit (10[1-9]|1[1-9][0-9]|[2-9][0-9][0-9]|[1-9][0-9][0-9][0-9]+) shows all\))\.|> Showing [0-9]+ of [0-9]+ (callers|callees); pass limit: ((100|[1-9][0-9]?) to show all|100 for the most \(the CLI --limit (10[1-9]|1[1-9][0-9]|[2-9][0-9][0-9]|[1-9][0-9][0-9][0-9]+) shows all\))\.|Showing [0-9]+ of [0-9]+ (callers|callees); pass --limit [0-9]+ to show all\.|- … \+[0-9]+ more; pass --limit [0-9]+ to show all\.)$";

/// One reason as the answer gives it: its JSON `kind` (None in text, which prints only the words) and its words.
type Reason = (Option<String>, String);

pub fn judge_reasons(answer: &DoneAnswer) -> Option<RuleVerdict> {
    let json = stdout_json(&answer.stdout);
    let (reasons, line, cut) = match &json {
        Some(value) => (json_reasons(&value["completeness"]), None, (value["truncated"] == true).then_some((None, None, false))),
        None => {
            let (reasons, line) = text_reasons(answer);
            let cut = cut_line(answer).map(|(at, shown, outside)| (Some(at), Some(shown), outside));
            (reasons, line, cut)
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
        (None, Some((at, shown, outside))) if !given_cut => {
            let owner = cut_owner(answer, json.is_some(), shown.as_deref(), outside);
            (RuleOutcome::Fail("cut short, but no cut-short reason".into()), owner, at)
        }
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

fn cut_line(answer: &DoneAnswer) -> Option<(usize, String, bool)> {
    let colour = Regex::new(r"\x1b\[[0-9;]*m").ok()?;
    let shape = Regex::new(CUT_SHAPES).ok()?;
    let (lines, offset) = completeness_stream(answer);
    let clean = |line: &String| colour.replace_all(line, "").trim().to_string();
    let (at, shown) = lines.iter().map(clean).enumerate().find(|(_, line)| shape.is_match(line))?;
    let outside = lines[..at]
        .iter()
        .rev()
        .map(clean)
        .find(|line| line.starts_with("## ") || line.starts_with("**"))
        .is_some_and(|heading| heading.starts_with("## Outside focus ("));
    Some((offset + at + 1, shown, outside))
}

fn cut_owner(answer: &DoneAnswer, json: bool, shown: Option<&str>, outside: bool) -> &'static str {
    let list = shown.is_some_and(|line| line.starts_with("- "));
    let most = shown.is_some_and(|line| line.contains("for the most"));
    match (answer.tool.as_str(), answer.cli, json) {
        ("impact", _, _) => "tools crates/tool-nav/src/handlers/impact/impact_completeness.rs:24",
        ("callers" | "callees", true, true) => "server crates/cli-nav/src/nav_commands/graph/graph_json.rs:94",
        (_, true, false) if list => "server crates/cli-nav/src/nav_commands/graph/print_graph_text.rs",
        (_, true, false) if shown.is_some() => "server crates/cli-nav/src/nav_commands/graph/print_graph_text.rs:144",
        ("callers", false, true) => "tools crates/tool-nav/src/handlers/callers/callers_json.rs:86",
        ("callers" | "callees", false, false) if outside => "tools crates/tool-support/src/handlers/symbols/outside_focus_lines.rs:22",
        ("callers" | "callees", false, _) if list => "tools crates/tool-support/src/handlers/symbols/neighbour_sections.rs:57",
        ("callers" | "callees", false, _) if most => "tools crates/tool-support/src/handlers/symbols/limit_hint.rs:5",
        ("callers" | "callees", false, _) => "tools crates/tool-support/src/handlers/symbols/neighbour_cut_line.rs:10",
        _ => "tools crates/tool-support/src/completeness/reason_details.rs:18",
    }
}
