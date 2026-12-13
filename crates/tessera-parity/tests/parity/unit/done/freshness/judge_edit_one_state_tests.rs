use crate::done::RuleOutcome;
use crate::done::freshness::{judge_edit_one_state, CaseFiles};

/// An expected outcome: PASS, or FAIL or NOT RUN with the words its reason starts with.
#[derive(Debug, Clone, Copy)]
enum Want {
    Pass,
    Fail(&'static str),
    NotRun(&'static str),
}

/// The case with both during steps answering `during` and both after steps `after`.
fn case(edited_first: &str, during: &str, after: &str) -> CaseFiles {
    let facts = [("fn", "parityEditProbe"), ("callee", "removeState"), ("marker", "parity-edit-marker"), ("edited-first", edited_first)];
    let steps = [("during-explore", during), ("during-node", during), ("after-explore", after), ("after-node", after)];
    CaseFiles {
        case: "edit-while-query".into(),
        steps: steps.iter().map(|(step, text)| (step.to_string(), text.to_string())).collect(),
        facts: facts.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect(),
    }
}

const OLDER: &str = "Symbol \"parityEditProbe\" not found in the codebase\n\nIndex: 4e076e8 write 1\n--- exit 0 ---\n";
const SHOWN_1: &str = "- parityEditProbe → removeState\n387\t    return \"parity-edit-marker\"\n\nIndex: 4e076e8 write 1\n--- exit 0 ---\n";
const SHOWN_2: &str = "- parityEditProbe → removeState\n387\t    return \"parity-edit-marker\"\n\nIndex: 4e076e8 write 2\n--- exit 0 ---\n";
const UNSETTLED_1: &str = "May be missing edges: cut short by the index changing during all 3 reads\nIndex: 4e076e8 write 1\n--- exit 0 ---\n";
const NO_STATE: &str = "387\t    return \"parity-edit-marker\"\n--- exit 0 ---\n";

fn zut_judge_edit_one_state() {
    let during_unrun = Want::NotRun("the edit landed after the during answers were written");
    let not_seen = Want::Fail("write 1, not above the during answer's write 1: the edit's catch-up was not seen");
    for (name, case, expected) in [
        ("spec: the during answers read the older state, the next ones see the edit", case("yes", OLDER, SHOWN_2), [Want::Pass; 4]),
        ("the during answers already read the edit's state", case("yes", SHOWN_1, SHOWN_1), [Want::Pass; 4]),
        ("the next answers miss the edit's catch-up", case("yes", OLDER, OLDER), [Want::Pass, Want::Pass, not_seen, not_seen]),
        ("an unsettled next read", case("yes", OLDER, UNSETTLED_1), [Want::Pass; 4]),
        ("an unsettled during read", case("yes", UNSETTLED_1, OLDER), [Want::Pass; 4]),
        ("the edit landed late", case("no", OLDER, SHOWN_2), [during_unrun, during_unrun, Want::Pass, Want::Pass]),
        (
            "the during answers name no state",
            case("yes", NO_STATE, SHOWN_2),
            [
                Want::Fail("names no index state"),
                Want::Fail("names no index state"),
                Want::NotRun("the during-explore answer names no state"),
                Want::NotRun("the during-node answer names no state"),
            ],
        ),
        (
            "the after answers name no state",
            case("yes", OLDER, NO_STATE),
            [Want::Pass, Want::Pass, Want::Fail("names no index state"), Want::Fail("names no index state")],
        ),
    ] {
        let verdicts = judge_edit_one_state(&case);
        let answers: Vec<&str> = verdicts.iter().map(|verdict| verdict.answer.as_str()).collect();
        assert_eq!(
            answers,
            ["case/edit-while-query/during-explore", "case/edit-while-query/during-node", "case/edit-while-query/after-explore", "case/edit-while-query/after-node"],
            "{name}"
        );
        for (verdict, want) in verdicts.iter().zip(expected) {
            assert_eq!(verdict.rule, 54, "{name}");
            match (&verdict.outcome, want) {
                (RuleOutcome::Pass, Want::Pass) => {}
                (RuleOutcome::Fail(why), Want::Fail(words)) | (RuleOutcome::NotRun(why), Want::NotRun(words)) => {
                    assert!(why.starts_with(words), "{name}: {}: {why}", verdict.answer)
                }
                (got, want) => panic!("{name}: {}: outcome {got:?}, expected {want:?}", verdict.answer),
            }
        }
    }
    let unrun = judge_edit_one_state(&CaseFiles { case: "edit-while-query".into(), ..CaseFiles::default() });
    assert_eq!(unrun.len(), 1, "a case that did not run");
    assert_eq!(unrun[0].answer, "case/edit-while-query/facts");
    assert!(matches!(&unrun[0].outcome, RuleOutcome::NotRun(why) if why.starts_with("facts.tsv lacks")), "{unrun:?}");
}

case_table! {
    zut_judge_edit_one_state,
}
