//! Splits a comparison's differences into those no known-differences row covers and those one does (ADR 0001).
use crate::answer_key::AnswerKey;
use crate::difference::Difference;
use crate::known_difference::KnownDifference;

/// The differences in `diffs` that no row of `known` covers (still to judge), and those a row covers, each with
/// that row's id and reason (`#<id> <reason>`). A row covers a difference when one of its `answers` patterns
/// matches the difference's answer in the set `language` (known_difference.rs gives the pattern form). Rows
/// handled by normalising cover nothing here: their spelling is gone before the comparison. Json-key rows cover
/// nothing here either: split_json_key handles them. Both lists keep the order of `diffs`.
pub fn split_known(
    diffs: Vec<Difference>,
    known: &[KnownDifference],
    language: &str,
) -> (Vec<Difference>, Vec<(Difference, String)>) {
    let mut failures = Vec::new();
    let mut excused = Vec::new();
    for d in diffs {
        let row = known
            .iter()
            .find(|k| k.answers.iter().any(|p| matches(p, d.key(), language)));
        match row {
            Some(k) => excused.push((d, format!("#{} {}", k.id, k.reason))),
            None => failures.push(d),
        }
    }
    (failures, excused)
}

/// Whether `tool/query@language` (each part `*` or exact) names `key` in the set `language`. The query part is
/// everything between the first `/` and the last `@`, so a scenario query with its own `/` matches whole.
fn matches(pattern: &str, key: &AnswerKey, language: &str) -> bool {
    let Some((answer, lang)) = pattern.rsplit_once('@') else {
        return false;
    };
    let Some((tool, query)) = answer.split_once('/') else {
        return false;
    };
    let part = |want: &str, got: &str| want == "*" || want == got;
    part(tool, &key.tool) && part(query, &key.query) && part(lang, language)
}
