// codechi:test zut
use crate::done::lineage::{judge_parent_link, LineageRun};
use crate::done::RuleOutcome::{self, Fail, Pass};

#[test]
fn zut_judge_parent_link() {
    let branches = "lineage-develop lineage-zone lineage-request ";
    let mut failed = Vec::new();
    for (row, shape_levels, branches, facts, want) in [
        (
            "right",
            "3",
            branches,
            vec![("trunk", "lineage-develop"), ("parent_level_2", "lineage-develop"), ("parent_level_3", "lineage-zone")],
            vec![("r/parent/level-1", Pass), ("r/parent/level-2", Pass), ("r/parent/level-3", Pass)],
        ),
        (
            "missing and wrong",
            "3",
            branches,
            vec![("trunk", ""), ("parent_level_2", ""), ("parent_level_3", "lineage-develop")],
            vec![
                ("r/parent/level-1", Fail("trunk missing, want lineage-develop".into())),
                ("r/parent/level-2", Fail("parent link missing, want lineage-develop".into())),
                ("r/parent/level-3", Fail("parent link lineage-develop, want lineage-zone".into())),
            ],
        ),
        (
            "wrong trunk",
            "1",
            branches,
            vec![("trunk", "main")],
            vec![("r/parent/level-1", Fail("trunk main, want lineage-develop".into()))],
        ),
        (
            "absent, not broke",
            "2",
            branches,
            vec![],
            vec![
                ("r/parent/level-1", Fail("no trunk read".into())),
                ("r/parent/level-2", Fail("no parent link read".into())),
            ],
        ),
        (
            "absent after a break",
            "3",
            branches,
            vec![("trunk", "lineage-develop"), ("broke", "level_2: stop")],
            vec![("r/parent/level-1", Pass)],
        ),
        (
            "no branches",
            "2",
            "",
            vec![("trunk", "lineage-develop"), ("parent_level_2", "lineage-develop")],
            vec![
                ("r/parent/level-1", Fail("missing branches".into())),
                ("r/parent/level-2", Fail("missing branches".into())),
            ],
        ),
        ("no shape levels", "", branches, vec![("trunk", "lineage-develop")], vec![]),
    ] {
        let shape = [("shape_levels", shape_levels), ("branches", branches)];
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
