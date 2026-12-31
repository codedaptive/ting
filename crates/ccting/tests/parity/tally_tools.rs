//! Count the union of answer and skipped keys once, in deterministic tool order.
use std::collections::{BTreeMap, BTreeSet};

use crate::answer_key::AnswerKey;
use crate::difference::Difference;
use crate::parity_outcome::ParityOutcome;
use crate::tool_tally::ToolTally;

pub fn tally_tools(outcome: &ParityOutcome) -> Vec<ToolTally> {
    let mut rows = BTreeMap::new();
    let listed = |list: &[(Difference, String)], key: &AnswerKey| list.iter().any(|(diff, _)| diff.key() == key);
    for key in outcome.left.keys().chain(outcome.right.keys())
        .chain(outcome.skipped.iter().map(|(key, _)| key)).collect::<BTreeSet<_>>() {
        let row = rows.entry(key.tool.clone()).or_insert_with(|| ToolTally {
            tool: key.tool.clone(), compared: 0, equal: 0, different: 0, known: 0, better: 0, reported: 0,
            skipped: 0, k28: 0,
        });
        if outcome.skipped.iter().any(|(skip, _)| skip == key) {
            row.skipped += 1;
            continue;
        }
        row.compared += 1;
        if let Some((_, tag)) = outcome.differences.iter().find(|(diff, _)| diff.key() == key) {
            row.different += 1;
            row.k28 += usize::from(tag.is_some());
        } else if listed(&outcome.known, key) {
            row.known += 1;
        } else if listed(&outcome.better, key) {
            row.better += 1;
        } else if listed(&outcome.reported, key) {
            row.reported += 1;
        } else {
            row.equal += 1;
        }
    }
    rows.into_values().collect()
}
