use regex::Regex;

use super::{completeness_line_details, DoneAnswer};
use crate::done::{stdout_json, RuleOutcome, RuleVerdict};

/// Words that say what exists rather than what the search found (SPEC-ting-server rule 47: never that a symbol
/// has no callers, is unused or is dead; orphans' entries are symbols with no callers found, never orphaned). Saying
/// that no thing exists (one word or several before `exist`, as `No test files exist in the index`), that a thing
/// does not exist, or that a name is not in the codebase or the code claims more than the search could: only the
/// index was searched.
const CLAIMS: &str = r"(?i)\b(has no callers|have no callers|no (\w+ )+exists?|(does not|doesn['’]t) exist|unused|dead|orphaned|in the (codebase|code))\b";
/// Words that say the index was searched and what it found: rule 47's example `No callers found in the index`, and
/// affected's `No test files reached through the code graph from the changed files.` Only that whole phrase counts:
/// affected's basis line (`Tests reached through the code graph, not tests shown to cover the change.`) says how
/// tests are chosen, not what this search found.
const SEARCHED: &str = r"(?i)\b(found in the index|reached through the code graph from the changed files)\b";
/// Quoted names and suggestions, which are entries' names and not the answer's own words.
const QUOTED: &str = r#""[^"]*"|`[^`]*`| — did you mean: .*$"#;
/// The heading orphans gives its entries (rule 47).
const ORPHANS_HEADING: &str = "symbols with no callers found";

pub fn judge_empty_answer(answer: &DoneAnswer) -> Option<RuleVerdict> {
    let orphans = answer.tool == "orphans";
    let looks = (answer.id.contains("/absent.") || orphans) && !answer.quiet;
    if !looks || stdout_json(&answer.stdout).is_some() {
        return None;
    }
    let (claims, searched, quoted) = (Regex::new(CLAIMS).ok()?, Regex::new(SEARCHED).ok()?, Regex::new(QUOTED).ok()?);
    let is_end = |line: &str| {
        completeness_line_details(line).is_some() || line.starts_with("Stale: ") || line.starts_with("Index: ")
    };
    let prose: Vec<(usize, String)> = (answer.stdout.iter().enumerate())
        .filter(|(_, line)| !line.starts_with(char::is_whitespace) && !is_end(line))
        .map(|(index, line)| (index, quoted.replace_all(line, "").into_owned()))
        .collect();
    let says_searched = |line: &str| if orphans { line.starts_with(ORPHANS_HEADING) } else { searched.is_match(line) };
    let end = answer.stdout.iter().position(|line| completeness_line_details(line).is_some());
    let (outcome, line) = if let Some((index, words)) = prose.iter().find(|(_, words)| claims.is_match(words)) {
        (RuleOutcome::Fail(format!("`{words}` says what exists")), Some(index + 1))
    } else {
        match prose.iter().find(|(_, words)| says_searched(words)) {
            None => (RuleOutcome::Fail("no line says what was searched".into()), None),
            Some((index, _)) if end.is_some_and(|at| at < *index) => {
                (RuleOutcome::Fail("the completeness line comes before what was searched".into()), Some(index + 1))
            }
            Some((index, _)) => (RuleOutcome::Pass, Some(index + 1)),
        }
    };
    let judged = line.and_then(|at| answer.stdout.get(at - 1)).map(|text| text.to_lowercase()).unwrap_or_default();
    Some(RuleVerdict { rule: 47, answer: answer.id.clone(), line, outcome, owner: empty_owner(answer, &judged).to_string() })
}

fn empty_owner(answer: &DoneAnswer, judged: &str) -> &'static str {
    match (answer.tool.as_str(), answer.cli) {
        ("orphans", _) => "tools crates/tool-orphans/src/render/text_report.rs:18",
        ("affected", _) => "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:104",
        (_, true) => "server crates/cli-nav/src/nav_commands/graph/not_found_line.rs:16",
        ("impact", false) => "tools crates/tool-nav/src/handlers/impact/impact_parts.rs:27",
        _ if judged.starts_with("- (no callers found in the index)") => {
            "tools crates/tool-support/src/handlers/symbols/neighbour_sections.rs:46"
        }
        _ if judged.contains("no callers") => {
            "tools crates/tool-support/src/handlers/symbols/single_definition_listing.rs:33"
        }
        _ => "tools crates/tool-support/src/handlers/symbols/neighbour_parts.rs:39",
    }
}
