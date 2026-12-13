use crate::done::RuleOutcome;
use crate::done::freshness::{judge_branch_switch, CaseFiles};

const PIN: &str = "4e076e80da2779acfb84086b17f6173b0df5568e";
const OLD: &str = "df3fc82950efc58845d02ebd864e6bc5e9772db9";
const FILE: &str = "apps/mootx01/Sources/mootx01/Commands/UpgradeCommand.swift";

fn case(at_once: &str, fresh: &str) -> CaseFiles {
    let facts = [("pin", PIN), ("old", OLD), ("file", FILE), ("symbol", "removeRedundantCodexDirectEntry")];
    let steps = [("at-once-explore", at_once), ("at-once-node", at_once), ("fresh-explore", fresh)];
    CaseFiles {
        case: "branch-switch".into(),
        steps: steps.iter().map(|(step, text)| (step.to_string(), text.to_string())).collect(),
        facts: facts.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect(),
    }
}

/// An answer in text whose foot is `foot`, after the body `body`.
fn text(body: &str, foot: &str) -> String {
    format!("{body}\n\n{foot}\n--- exit 0 ---\n")
}

fn zut_judge_branch_switch() {
    let at_old = text("12\tstruct UpgradeCommand {}", "Index: df3fc82950efc58845d02ebd864e6bc5e9772db9 write 2");
    for (name, at_once, fresh, expected) in [
        ("caught up at once, and the fresh answer names the new commit", at_old.clone(), at_old.clone(), [None, None, None]),
        (
            "spec: cannot wait, so names both revisions and lists the differing file stale",
            text(
                "> HEAD df3fc82 differs from the index's 4e076e8",
                "Stale: apps/mootx01/Sources/mootx01/Commands/UpgradeCommand.swift\nIndex: 4e076e80da2779acfb84086b17f6173b0df5568e write 1",
            ),
            at_old.clone(),
            [None, None, None],
        ),
        (
            "answers from the pin as if nothing moved",
            text("12\tstruct UpgradeCommand {}", "Index: 4e076e80da2779acfb84086b17f6173b0df5568e write 1"),
            text("12\tstruct UpgradeCommand {}", "Index: 4e076e80da2779acfb84086b17f6173b0df5568e write 1"),
            [Some("names 4e076e80"), Some("names 4e076e80"), Some("the fresh answer names 4e076e80")],
        ),
        (
            "names the new commit but shows the pin's function",
            text("40\tfunc removeRedundantCodexDirectEntry() {}", "Index: df3fc82950efc58845d02ebd864e6bc5e9772db9 write 2"),
            at_old.clone(),
            [Some("names df3fc82 but shows"), Some("names df3fc82 but shows"), None],
        ),
    ] {
        let verdicts = judge_branch_switch(&case(&at_once, &fresh));
        let answers: Vec<&str> = verdicts.iter().map(|verdict| verdict.answer.as_str()).collect();
        assert_eq!(answers, ["case/branch-switch/at-once-explore", "case/branch-switch/at-once-node", "case/branch-switch/fresh-explore"], "{name}");
        for (verdict, want) in verdicts.iter().zip(expected) {
            assert_eq!(verdict.rule, 55, "{name}");
            match (&verdict.outcome, want) {
                (RuleOutcome::Pass, None) => {}
                (RuleOutcome::Fail(why), Some(words)) => assert!(why.starts_with(words), "{name}: {why}"),
                (got, want) => panic!("{name}: {}: outcome {got:?}, expected {want:?}", verdict.answer),
            }
        }
    }
    let unrun = judge_branch_switch(&CaseFiles { case: "branch-switch".into(), ..CaseFiles::default() });
    assert_eq!(unrun.len(), 1, "a case that did not run");
    assert_eq!(unrun[0].answer, "case/branch-switch/facts");
    assert!(matches!(&unrun[0].outcome, RuleOutcome::NotRun(why) if why.starts_with("facts.tsv lacks")), "{unrun:?}");
}

case_table! {
    zut_judge_branch_switch,
}
