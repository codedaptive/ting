//! Rule 49 on a text answer: its marks have the spec's form where they appear.
use super::{answer_owner, explore_edge_lines, mark_form_failure, AnswerKind};
use crate::done::{RuleOutcome, RuleVerdict};
use crate::transcript_body::transcript_body;
use crate::uncertain_mark::UNCERTAIN_MARK;

/// Where explore prints a Flow arrow with its marks (develop 7e76bcbf).
const FLOW_OWNER: &str = "tools crates/tool-explore/src/handlers/explore/flow/build_flow_narrative.rs:86";

/// Rule 49's text form on answer `id` of `kind` (SPEC-ting-server rule 49). Explore: one verdict for its
/// Relationships lines and one for its Flow arrows, each only when the answer has such lines; every edge line's
/// marks are `[name only]`, `[low confidence <n>]` or both in that order, ending the line (mark_form_failure).
/// Impact and affected text: one verdict; each entry mark `[reached only through uncertain edges]` follows its
/// entry after one space and ends it (the end of the line, or `, ` before the next entry), and no entry line
/// carries an edge's mark. Any other kind: no verdict. A FAIL names the first failing line and how many failed.
pub fn judge_text_marks(id: &str, kind: AnswerKind, text: &str) -> Vec<RuleVerdict> {
    match kind {
        AnswerKind::ExploreText => {
            let edges = explore_edge_lines(text);
            [(false, answer_owner(kind)), (true, FLOW_OWNER)]
                .into_iter()
                .filter(|(flow, _)| edges.iter().any(|edge| edge.flow == *flow))
                .map(|(flow, owner)| {
                    let failures = edges
                        .iter()
                        .filter(|edge| edge.flow == flow)
                        .filter_map(|edge| Some((edge.line, mark_form_failure(&edge.text)?)));
                    verdict(id, failures.collect(), owner)
                })
                .collect()
        }
        AnswerKind::ImpactMcpText | AnswerKind::ImpactCliText | AnswerKind::AffectedText => {
            let failures = transcript_body(text)
                .enumerate()
                .filter_map(|(at, line)| Some((at + 1, entry_mark_failure(line)?)));
            vec![verdict(id, failures.collect(), answer_owner(kind))]
        }
        _ => Vec::new(),
    }
}

/// Why an entry line's marks are not rule 49's entry form; None when they are, or when it has none.
fn entry_mark_failure(line: &str) -> Option<String> {
    if line.contains("[name only]") || line.contains("[low confidence") {
        return Some("an entry line carries an edge's mark".into());
    }
    let well_formed = |entry: &str| {
        entry
            .strip_suffix(UNCERTAIN_MARK)
            .and_then(|rest| rest.strip_suffix(' '))
            .is_some_and(|name| !name.trim().is_empty() && !name.ends_with(' ') && !name.contains(UNCERTAIN_MARK))
    };
    let mut marked = line.split(", ").filter(|entry| entry.contains(UNCERTAIN_MARK));
    (!marked.all(well_formed))
        .then(|| "`[reached only through uncertain edges]` does not end its entry, one space after it".into())
}

/// PASS when `failures` is empty, else a FAIL at the first one's line.
fn verdict(id: &str, failures: Vec<(usize, String)>, owner: &str) -> RuleVerdict {
    let first = failures.first();
    RuleVerdict {
        rule: 49,
        answer: id.to_string(),
        line: first.map(|(line, _)| *line),
        outcome: first.map_or(RuleOutcome::Pass, |(_, why)| {
            RuleOutcome::Fail(match failures.len() {
                1 => why.clone(),
                n => format!("{why} (and {} more lines)", n - 1),
            })
        }),
        owner: owner.to_string(),
    }
}
