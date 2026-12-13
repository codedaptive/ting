//! Splits a comparison's differences into those no json-key row of the known-differences list covers and those one
//! does: Tessera's JSON answer carries a top-level key the fork's lacks, and is otherwise the fork's answer.
use serde_json::Value;

use crate::answer_json::answer_json;
use crate::answer_set::AnswerSet;
use crate::difference::Difference;
use crate::known_difference::KnownDifference;

/// The differences in `diffs` no json-key row of `known` covers (still to judge), and those the rows cover, each
/// with the ids and reasons of the rows used (`#<id> <reason>`, several joined by `; `). A row covers a difference in
/// an answer both `left` (the fork's) and `right` (Tessera's) hold when: both stdouts parse as JSON objects
/// (answer_json); the right object has the row's key at its top level and the left object does not; with every such
/// key removed, the right object prints as the left one does (key order counts: the workspace's serde_json keeps
/// insertion order); and the lines from the first `--- ` line on (stderr and exit) are byte-equal. A key the fork
/// also has is never set aside. Missing answers and the sets' texts are left as they are. Both lists keep the order
/// of `diffs`.
pub fn split_json_key(
    diffs: Vec<Difference>,
    known: &[KnownDifference],
    left: &AnswerSet,
    right: &AnswerSet,
) -> (Vec<Difference>, Vec<(Difference, String)>) {
    let mut failures = Vec::new();
    let mut excused = Vec::new();
    for d in diffs {
        match covering_rows(&d, known, left, right) {
            Some(reason) => excused.push((d, reason)),
            None => failures.push(d),
        }
    }
    (failures, excused)
}

/// `#<id> <reason>` of the json-key rows that cover `d`, or `None` when none does.
fn covering_rows(
    d: &Difference,
    known: &[KnownDifference],
    left: &AnswerSet,
    right: &AnswerSet,
) -> Option<String> {
    let Difference::Differs { key, .. } = d else {
        return None;
    };
    let (fork_text, ting_text) = (left.get(key)?, right.get(key)?);
    if tail(fork_text) != tail(ting_text) {
        return None;
    }
    let Value::Object(fork) = answer_json(fork_text)? else {
        return None;
    };
    let Value::Object(mut ting) = answer_json(ting_text)? else {
        return None;
    };
    let rows: Vec<&KnownDifference> = known
        .iter()
        .filter(|k| {
            k.json_key
                .as_ref()
                .is_some_and(|j| ting.contains_key(j) && !fork.contains_key(j))
        })
        .collect();
    for row in &rows {
        ting.shift_remove(row.json_key.as_deref()?);
    }
    let equal = !rows.is_empty() && Value::Object(ting).to_string() == Value::Object(fork).to_string();
    equal.then(|| {
        rows.iter()
            .map(|k| format!("#{} {}", k.id, k.reason))
            .collect::<Vec<_>>()
            .join("; ")
    })
}

/// The part of an answer from its first `--- ` line on (bin/lib.sh's stderr and exit lines), or "" when it has none.
fn tail(text: &str) -> &str {
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if line.starts_with("--- ") {
            return &text[at..];
        }
        at += line.len();
    }
    ""
}
