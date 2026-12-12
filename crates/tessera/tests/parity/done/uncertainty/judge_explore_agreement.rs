//! Rule 50 on an explore text answer: its marks agree with `suspects`.
use super::{explore_edge_lines, EdgeLine, SuspectEdges};
use crate::done::{RuleOutcome, RuleVerdict};
use crate::scorecard::strip_marks;

/// Where an edge's marks are decided, with suspects' own two tests (develop 7e76bcbf).
const OWNER: &str = "tools crates/tool-support/src/queries_shared/mark_edge.rs:17";
/// Rule 50's line for low confidence: the fork's cutoff for `suspects`.
const LOW_CONFIDENCE: f64 = 0.8;

pub fn judge_explore_agreement(id: &str, text: &str, suspects: &SuspectEdges) -> RuleVerdict {
    let edges = explore_edge_lines(text);
    let mut failures: Vec<(usize, String)> = edges
        .iter()
        .flat_map(|edge| mark_failures(edge, suspects).into_iter().map(|why| (edge.line, why)))
        .collect();
    let candidates = || edges.iter().filter(|edge| can_be_name_only(edge));
    for edge in candidates() {
        let pair = (edge.source.clone(), edge.target.clone());
        let same = || candidates().filter(move |other| other.source == edge.source && other.target == edge.target);
        let first = same().next().is_some_and(|other| other.line == edge.line);
        let marked = same().any(|other| strip_marks(&other.text).0 != other.text);
        if first && !marked && suspects.names.contains(&pair) {
            let why = format!("suspects lists {} → {}, shown with no mark", edge.source, edge.target);
            failures.push((edge.line, why));
        }
    }
    failures.sort_by_key(|(line, _)| *line);
    let first = failures.first();
    RuleVerdict {
        rule: 50,
        answer: id.to_string(),
        line: first.map(|(line, _)| *line),
        outcome: first.map_or(RuleOutcome::Pass, |(_, why)| {
            RuleOutcome::Fail(match failures.len() {
                1 => why.clone(),
                n => format!("{why} (and {} more)", n - 1),
            })
        }),
        owner: OWNER.to_string(),
    }
}

fn can_be_name_only(edge: &EdgeLine) -> bool {
    matches!(edge.kind.as_str(), "calls" | "references")
}

fn mark_failures(edge: &EdgeLine, suspects: &SuspectEdges) -> Vec<String> {
    let (_, confidence, name_only) = strip_marks(&edge.text);
    let mut failures = Vec::new();
    if let Some(n) = confidence.filter(|n| *n >= LOW_CONFIDENCE) {
        failures.push(format!("`[low confidence {n}]` is not below 0.8"));
    }
    if !name_only {
        return failures;
    }
    if !can_be_name_only(edge) {
        failures.push(format!("`[name only]` on a {} edge", edge.kind));
    } else if !suspects.names.contains(&(edge.source.clone(), edge.target.clone())) {
        failures.push(format!("`[name only]` on {} → {}, which suspects does not list", edge.source, edge.target));
    }
    failures
}
