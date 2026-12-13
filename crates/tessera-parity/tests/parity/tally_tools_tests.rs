//! The per-tool tally over a hand-made comparison outcome: every key either set answers counts once for its tool, as
//! skipped (not compared) or compared, and a compared one as equal, known, better, reported or different (judged); an
//! unresolved tag counts as unresolved and still as different (a tag labels, it excuses nothing). One row per tool,
//! in tool name order.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::difference::Difference;
use crate::parity_outcome::ParityOutcome;
use crate::tally_tools::tally_tools;
use crate::tool_tally::ToolTally;

fn key(tool: &str, query: &str) -> AnswerKey {
    AnswerKey::new(tool, query)
}

fn set(answers: &[(&str, &str, &str)]) -> AnswerSet {
    answers
        .iter()
        .map(|(t, q, text)| (key(t, q), text.to_string()))
        .collect()
}

fn row(tool: &str, n: [usize; 8]) -> ToolTally {
    ToolTally {
        tool: tool.into(),
        compared: n[0],
        equal: n[1],
        different: n[2],
        known: n[3],
        better: n[4],
        reported: n[5],
        skipped: n[6],
        k28: n[7],
    }
}

fn differs(tool: &str, query: &str) -> Difference {
    Difference::Differs { key: key(tool, query), line: 1, left: "l".into(), right: "r".into() }
}

/// callers: a differs (unresolved), b equal, c missing on the right but known. node: n skipped. search: s differs
/// (unresolved, empty right), t missing on the right (not skipped), u only on the right. status: text equal, json
/// reported. callees: x better.
fn outcome() -> ParityOutcome {
    let left = set(&[
        ("callers", "a", "x\ny\n"),
        ("callers", "b", "same\n"),
        ("callers", "c", "l1\n"),
        ("node", "n", "n\n"),
        ("search", "s", "r1\nr2\n"),
        ("search", "t", "t\n"),
        ("status", "text", "**Pending resolution:** 3\n"),
        ("status", "json", "l\n"),
        ("callees", "x", "l\n"),
    ]);
    let right = set(&[
        ("callers", "a", "x\n"),
        ("callers", "b", "same\n"),
        ("search", "s", ""),
        ("search", "u", "u\n"),
        ("status", "text", "**Pending resolution:** 3\n"),
        ("status", "json", "r\n"),
        ("callees", "x", "r\n"),
    ]);
    ParityOutcome {
        left,
        right,
        differences: vec![
            (
                Difference::Differs {
                    key: key("callers", "a"),
                    line: 2,
                    left: "y".into(),
                    right: String::new(),
                },
                Some("unresolved (unresolved references)"),
            ),
            (
                Difference::Differs {
                    key: key("search", "s"),
                    line: 1,
                    left: "r1".into(),
                    right: String::new(),
                },
                Some("unresolved (search missing results)"),
            ),
            (
                Difference::MissingRight {
                    key: key("search", "t"),
                },
                None,
            ),
            (
                Difference::MissingLeft {
                    key: key("search", "u"),
                },
                None,
            ),
        ],
        known: vec![(
            Difference::MissingRight {
                key: key("callers", "c"),
            },
            "#4 kernel".to_string(),
        )],
        better: vec![(differs("callees", "x"), "better: correct c1".into())],
        reported: vec![(differs("status", "json"), "not a core answer".into())],
        cli: Vec::new(),
        skipped: vec![(key("node", "n"), "not served: --fresh".to_string())],
    }
}

fn tally_tools_counts_each_tool_compared_equal_different_known_skipped_and_k28() {
    assert_eq!(
        tally_tools(&outcome()),
        vec![
            //                compared equal different known better reported skipped k28
            row("callees", [1, 0, 0, 0, 1, 0, 0, 0]),
            row("callers", [3, 1, 1, 1, 0, 0, 0, 1]),
            row("node", [0, 0, 0, 0, 0, 0, 1, 0]),
            row("search", [3, 0, 3, 0, 0, 0, 0, 1]),
            row("status", [2, 1, 0, 0, 0, 1, 0, 0]),
        ]
    );
}

fn tally_tools_counts_cli_answers_as_ordinary_compared_answers() {
    let mut o = outcome();
    o.cli = vec![key("callers", "a"), key("callers", "b")];
    assert_eq!(tally_tools(&o), vec![
        row("callees", [1, 0, 0, 0, 1, 0, 0, 0]),
        row("callers", [3, 1, 1, 1, 0, 0, 0, 1]),
        row("node", [0, 0, 0, 0, 0, 0, 1, 0]),
        row("search", [3, 0, 3, 0, 0, 0, 0, 1]),
        row("status", [2, 1, 0, 0, 0, 1, 0, 0]),
    ]);
}

fn tally_tools_counts_a_skip_absent_from_both_answer_sets() {
    let outcome = ParityOutcome {
        left: AnswerSet::new(),
        right: AnswerSet::new(),
        differences: Vec::new(),
        known: Vec::new(),
        better: Vec::new(),
        reported: Vec::new(),
        cli: Vec::new(),
        skipped: vec![(key("checkpoint", "plain"), "no MCP tool".into())],
    };
    assert_eq!(tally_tools(&outcome), vec![row("checkpoint", [0, 0, 0, 0, 0, 0, 1, 0])]);
}

fn tally_tools_of_two_equal_sets_counts_everything_equal() {
    let both = set(&[("files", "flat", "a\n"), ("files", "tree", "b\n")]);
    let got = tally_tools(&ParityOutcome {
        left: both.clone(),
        right: both,
        differences: Vec::new(),
        known: Vec::new(),
        better: Vec::new(),
        reported: Vec::new(),
        cli: Vec::new(),
        skipped: Vec::new(),
    });
    assert_eq!(got, vec![row("files", [2, 2, 0, 0, 0, 0, 0, 0])]);
}

case_table! {
    tally_tools_counts_each_tool_compared_equal_different_known_skipped_and_k28,
    tally_tools_counts_cli_answers_as_ordinary_compared_answers,
    tally_tools_counts_a_skip_absent_from_both_answer_sets,
    tally_tools_of_two_equal_sets_counts_everything_equal,
}
