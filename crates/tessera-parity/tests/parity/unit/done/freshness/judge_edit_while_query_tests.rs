use crate::done::RuleOutcome;
use crate::done::freshness::{judge_edit_while_query, CaseFiles};

const FILE: &str = "apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift";
const STEPS: [&str; 4] = ["during-explore", "during-node", "after-explore", "after-node"];

/// The case with every step answering `answer`, facts.tsv's `edited-first` line saying `edited_first` (none when None).
fn case(edited_first: Option<&str>, answer: &str) -> CaseFiles {
    let facts = [("file", FILE), ("fn", "parityEditProbe"), ("callee", "removeState"), ("marker", "parity-edit-marker")];
    let edited = edited_first.map(|value| ("edited-first", value));
    CaseFiles {
        case: "edit-while-query".into(),
        steps: STEPS.iter().map(|step| (step.to_string(), answer.to_string())).collect(),
        facts: facts.iter().copied().chain(edited).map(|(key, value)| (key.to_string(), value.to_string())).collect(),
    }
}

fn zut_judge_edit_while_query() {
    for (name, answer, failure) in [
        (
            "caught up: the marker and the edge",
            "**calls:**\n- parityEditProbe → removeState\n385\tfunc parityEditProbe() {\n387\t    return \"parity-edit-marker\"\n\nIndex: 4e076e8 write 2\n--- exit 0 ---\n",
            None,
        ),
        (
            "node's trail: the marker and Calls → the callee",
            "387\t    return \"parity-edit-marker\"\n**Calls →** removeState (a.swift:135)\n\nIndex: 4e076e8 write 2\n--- exit 0 ---\n",
            None,
        ),
        (
            "the older state: neither",
            "Symbol \"parityEditProbe\" not found in the codebase\n\nIndex: 4e076e8 write 1\n--- exit 0 ---\n",
            None,
        ),
        (
            "the source left out and the file listed stale",
            "> source left out\n\nStale: apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift\nIndex: 4e076e8 write 1\n--- exit 0 ---\n",
            None,
        ),
        (
            "an unsettled read",
            "May be missing edges: cut short by the index changing during all 3 reads\nIndex: 4e076e8 write 2\n--- exit 0 ---\n",
            None,
        ),
        (
            "the marker without the edge",
            "135\tstatic func removeState() {}\n387\t    return \"parity-edit-marker\"\n\nIndex: 4e076e8 write 1\n--- exit 0 ---\n",
            Some("shows `parity-edit-marker` but no edge parityEditProbe → removeState"),
        ),
        (
            "the edge without the marker",
            "- parityEditProbe → removeState\n135\tstatic func removeState() {}\n\nIndex: 4e076e8 write 2\n--- exit 0 ---\n",
            Some("shows the edge parityEditProbe → removeState but not `parity-edit-marker`"),
        ),
        (
            "the marker while the file is listed stale",
            "- parityEditProbe → removeState\n387\t    return \"parity-edit-marker\"\n\nStale: apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift\nIndex: 4e076e8 write 1\n--- exit 0 ---\n",
            Some("shows `parity-edit-marker` from disk while it lists"),
        ),
        ("no state named", "387\t    return \"parity-edit-marker\"\n--- exit 0 ---\n", Some("names no index state")),
    ] {
        let verdicts = judge_edit_while_query(&case(Some("yes"), answer));
        let answers: Vec<&str> = verdicts.iter().map(|verdict| verdict.answer.as_str()).collect();
        assert_eq!(
            answers,
            ["case/edit-while-query/during-explore", "case/edit-while-query/during-node", "case/edit-while-query/after-explore", "case/edit-while-query/after-node"],
            "{name}"
        );
        for verdict in verdicts {
            assert_eq!(verdict.rule, 55, "{name}");
            match (&verdict.outcome, failure) {
                (RuleOutcome::Pass, None) => {}
                (RuleOutcome::Fail(why), Some(words)) => assert!(why.starts_with(words), "{name}: {why}"),
                (got, want) => panic!("{name}: outcome {got:?}, expected {want:?}"),
            }
        }
    }
    let caught_up = "- parityEditProbe → removeState\n387\t    return \"parity-edit-marker\"\n\nIndex: 4e076e8 write 2\n--- exit 0 ---\n";
    let marker_only = "387\t    return \"parity-edit-marker\"\n\nIndex: 4e076e8 write 1\n--- exit 0 ---\n";
    for (name, edited_first, answer, after) in [
        ("the edit landed after the during answers: the after answers caught up", Some("no"), caught_up, None),
        ("the edit landed after the during answers: the after answers mix states", Some("no"), marker_only, Some("shows `parity-edit-marker` but no edge")),
        ("no edited-first fact", None, caught_up, None),
    ] {
        let verdicts = judge_edit_while_query(&case(edited_first, answer));
        assert_eq!(verdicts.len(), 4, "{name}");
        for verdict in &verdicts[..2] {
            let late = "the edit landed after the during answers were written: no race to judge";
            assert_eq!(verdict.outcome, RuleOutcome::NotRun(late.into()), "{name}: {}", verdict.answer);
        }
        for verdict in &verdicts[2..] {
            match (&verdict.outcome, after) {
                (RuleOutcome::Pass, None) => {}
                (RuleOutcome::Fail(why), Some(words)) => assert!(why.starts_with(words), "{name}: {why}"),
                (got, want) => panic!("{name}: {}: outcome {got:?}, expected {want:?}", verdict.answer),
            }
        }
    }
    let unrun = judge_edit_while_query(&CaseFiles { case: "edit-while-query".into(), ..CaseFiles::default() });
    assert_eq!(unrun.len(), 1, "a case that did not run");
    assert!(matches!(&unrun[0].outcome, RuleOutcome::NotRun(why) if why.starts_with("facts.tsv lacks")), "{unrun:?}");
}

case_table! {
    zut_judge_edit_while_query,
}
