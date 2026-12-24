// codechi:test zut
use crate::done::lineage::{judge_parent_link, LineageRun};
use crate::done::RuleOutcome::{self, Fail, NotRun, Pass};

#[test]
fn zut_judge_parent_link() {
    let shape = [("shape_levels", "3"), ("branches", "lineage-develop lineage-zone lineage-request ")];
    let mut failed = Vec::new();
    for (row, facts, want) in [
        (
            "right",
            vec![("attach", "vcs-parent"), ("parent_level_2", "lineage-develop"), ("parent_level_3", "lineage-zone")],
            vec![("r/parent/level-2", Pass), ("r/parent/level-3", Pass)],
        ),
        (
            "missing and wrong",
            vec![("attach", "vcs-parent"), ("parent_level_2", ""), ("parent_level_3", "lineage-develop")],
            vec![
                ("r/parent/level-2", Fail("parent link missing, want lineage-develop".into())),
                ("r/parent/level-3", Fail("parent link lineage-develop, want lineage-zone".into())),
            ],
        ),
        ("register-base", vec![("attach", "register-base")], vec![(
            "r/parent",
            NotRun("parent link not set: attach register-base".into()),
        )]),
    ] {
        let run = LineageRun {
            name: "r".into(),
            facts: shape.into_iter().chain(facts).map(|(key, value)| (key.into(), value.into())).collect(),
            steps: vec![],
            guidance: vec![],
            ninth: vec![],
            parent_moves: vec![],
        };
        let verdicts = judge_parent_link(&run);
        let got: Vec<(&str, RuleOutcome)> = verdicts.iter().map(|v| (v.answer.as_str(), v.outcome.clone())).collect();
        let owned = verdicts
            .iter()
            .all(|v| v.rule == 81 && v.owner == "parity crates/tessera/tests/parity/scenarios/lineage/run-shape.sh");
        if got != want || !owned {
            failed.push(format!("{row}: {verdicts:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
