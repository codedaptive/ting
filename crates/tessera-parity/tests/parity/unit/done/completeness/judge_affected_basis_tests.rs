use crate::done::RuleOutcome;
use crate::done::completeness::{judge_affected_basis, read_done_answer};

const TEXT: &str = "cli\taffected/q.cli-text\taffected\tf";
const JSON: &str = "cli\taffected/q.cli-json\taffected\tf\t-j";
const TEXT_OWNER: &str = "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:91";
const JSON_OWNER: &str = "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:78";

fn zut_judge_affected_basis() {
    for (case, row, text, expected) in [
        ("text: rule 48's line first", TEXT, "Tests reached through the code graph, not tests shown to cover the change.\n\nAffected test files (1):\n--- exit 0 ---\n", Some((None, Some(1), TEXT_OWNER))),
        ("text: the line not first", TEXT, "Affected test files (1):\nTests reached through the code graph, not tests shown to cover the change.\n--- exit 0 ---\n", Some((Some("opens with `Affected test files (1):`, not the basis line"), Some(1), TEXT_OWNER))),
        ("text: coverage words", TEXT, "Tests that cover the change.\n--- exit 0 ---\n", Some((Some("opens with `Tests that cover the change.`, not the basis line"), Some(1), TEXT_OWNER))),
        ("JSON: graph reachability", JSON, "{\"affectedTests\": [], \"basis\": \"graph-reachability\"}\n--- exit 0 ---\n", Some((None, None, JSON_OWNER))),
        ("JSON: no basis", JSON, "{\"affectedTests\": []}\n--- exit 0 ---\n", Some((Some("basis is null, not \"graph-reachability\""), None, JSON_OWNER))),
        ("JSON: another basis", JSON, "{\"basis\": \"coverage\"}\n--- exit 0 ---\n", Some((Some("basis is \"coverage\", not \"graph-reachability\""), None, JSON_OWNER))),
        ("quiet prints entries alone", "cli\taffected/q.cli-quiet\taffected\tf\t-q", "a/t.swift\n--- exit 0 ---\n", None),
        ("another tool", "cli\tcallers/q.cli-text\tcallers\tq", "Callers\n--- exit 0 ---\n", None),
    ] {
        let answer = read_done_answer(row, text).unwrap();
        let id = row.split('\t').nth(1).unwrap();
        let got = judge_affected_basis(&answer).map(|v| {
            assert_eq!((v.rule, v.answer.as_str()), (48, id), "{case}");
            (v.outcome, v.line, v.owner)
        });
        let expected = expected.map(|(failure, line, owner)| (failure.map_or(RuleOutcome::Pass, |why| RuleOutcome::Fail(why.into())), line, owner.to_string()));
        assert_eq!(got, expected, "{case}");
    }
}

case_table! {
    zut_judge_affected_basis,
}
