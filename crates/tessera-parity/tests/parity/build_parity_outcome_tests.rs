//! Assembly of a parity outcome from answer sets, known differences and both sides' skips.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::build_parity_outcome::build_parity_outcome;
use crate::difference::Difference;
use crate::known_difference::KnownDifference;
use crate::render_parity_report::render_parity_report;
use crate::tally_tools::tally_tools;

fn set(entries: &[(&str, &str, &str)]) -> AnswerSet {
    entries.iter().map(|(tool, query, text)| {
        (AnswerKey::new(tool, query), text.to_string())
    }).collect()
}

fn build_parity_outcome_starts_with_no_cli_keys() {
    let left = set(&[("search", "q-json", "A")]);
    let right = set(&[("search", "q-json", "A")]);
    let skips = set(&[("search", "q-json", "no MCP form: -j")]);
    let outcome = build_parity_outcome(left, right, &[], "corpus", &skips, &AnswerSet::new());
    assert!(outcome.cli.is_empty());
}

fn build_parity_outcome_applies_both_skip_lists_and_reports_absent_keys_once() {
    let left = set(&[("callers", "a", "same"), ("explore", "e", "answer")]);
    let right = set(&[("callers", "a", "same")]);
    let left_skips = set(&[
        ("checkpoint", "plain", "no MCP tool: checkpoint"),
        ("index", "build", "CLI index, not an MCP tool"),
    ]);
    let right_skips = set(&[
        ("checkpoint", "plain", "not served: checkpoint"),
        ("search", "x-json", "no MCP form: -j"),
        ("explore", "e", "not served: explore"),
        ("index", "build", "cold build by the machine server, not init"),
    ]);
    let outcome = build_parity_outcome(left, right, &[], "corpus", &left_skips, &right_skips);

    assert!(outcome.differences.is_empty());
    assert!(outcome.known.is_empty());
    let mut actual = outcome.skipped.clone();
    actual.sort();
    assert_eq!(actual, vec![
        (AnswerKey::new("checkpoint", "plain"), "no MCP tool: checkpoint".into()),
        (AnswerKey::new("explore", "e"), "not served: explore".into()),
        (AnswerKey::new("index", "build"), "CLI index, not an MCP tool".into()),
        (AnswerKey::new("search", "x-json"), "no MCP form: -j".into()),
    ]);
    let tallies = tally_tools(&outcome);
    for tool in ["checkpoint", "index", "search"] {
        let row = tallies.iter().find(|row| row.tool == tool).unwrap();
        assert_eq!((row.skipped, row.compared), (1, 0), "{tool}");
    }
    let report = render_parity_report(&outcome, "2026-11-05", "test", None);
    let skipped_section = report.split_once("## Skipped (4)\n").unwrap().1;
    assert!(skipped_section.contains("- checkpoint/plain: no MCP tool: checkpoint\n"));
}

fn build_parity_outcome_classifies_known_before_skips_and_keeps_unlisted_missing() {
    let left = set(&[("node", "missing", "answer"), ("search", "known", "answer")]);
    let right = set(&[("files", "right-only", "answer")]);
    let known = [KnownDifference {
        id: "1".into(),
        normalise: None,
        answers: vec!["search/known@corpus".into()],
        json_key: None,
        where_shown: "".into(),
        difference: "".into(),
        reason: "kernel".into(),
        source: "".into(),
    }];
    let left_skips = set(&[("files", "right-only", "not served on left")]);
    let right_skips = set(&[("search", "known", "also skipped on right")]);
    let outcome = build_parity_outcome(left, right, &known, "corpus", &left_skips, &right_skips);

    assert_eq!(outcome.differences, vec![(Difference::MissingRight {
        key: AnswerKey::new("node", "missing"),
    }, None)]);
    assert_eq!(outcome.known, vec![(Difference::MissingRight {
        key: AnswerKey::new("search", "known"),
    }, "#1 kernel".into())]);
    assert_eq!(outcome.skipped, vec![(
        AnswerKey::new("files", "right-only"), "not served on left".into(),
    )]);
}

case_table! {
    build_parity_outcome_starts_with_no_cli_keys,
    build_parity_outcome_applies_both_skip_lists_and_reports_absent_keys_once,
    build_parity_outcome_classifies_known_before_skips_and_keeps_unlisted_missing,
}
