// codechi:test zut
use crate::done::lineage::{judge_depth, LineageRun};
use crate::done::RuleOutcome::{self, Fail, Pass};

#[test]
fn zut_judge_depth() {
    let unread = Fail("no depth read".into());
    let mut failed = Vec::new();
    for (row, facts, want) in [
        (
            "depth equal",
            vec![("shape_levels", "3"), ("depth_level_1", "1"), ("depth_level_2", "2"), ("depth_level_3", "3")],
            vec![("r/depth/level-1", Pass), ("r/depth/level-2", Pass), ("r/depth/level-3", Pass)],
        ),
        (
            "depth differs, one verdict per level",
            vec![("shape_levels", "3"), ("depth_level_1", "1"), ("depth_level_2", "1"), ("depth_level_3", "3")],
            vec![
                ("r/depth/level-1", Pass),
                ("r/depth/level-2", Fail("depth 1, shape says 2".into())),
                ("r/depth/level-3", Pass),
            ],
        ),
        (
            "unread level after a broke is skipped",
            vec![("shape_levels", "3"), ("depth_level_1", "1"), ("broke", "level_1: not ready after 900 seconds")],
            vec![("r/depth/level-1", Pass)],
        ),
        ("ninth level is never judged", vec![("shape_levels", "9")], vec![
            ("r/depth/level-1", unread.clone()),
            ("r/depth/level-2", unread.clone()),
            ("r/depth/level-3", unread.clone()),
            ("r/depth/level-4", unread.clone()),
            ("r/depth/level-5", unread.clone()),
            ("r/depth/level-6", unread.clone()),
            ("r/depth/level-7", unread.clone()),
            ("r/depth/level-8", unread),
        ]),
    ] {
        let run = LineageRun {
            name: "r".into(),
            facts: facts.into_iter().map(|(key, value)| (key.into(), value.into())).collect(),
            steps: vec![],
            guidance: vec![],
            ninth: vec![],
            parent_moves: vec![],
        };
        let verdicts = judge_depth(&run);
        let got: Vec<(&str, RuleOutcome)> = verdicts.iter().map(|v| (v.answer.as_str(), v.outcome.clone())).collect();
        let owned = verdicts
            .iter()
            .all(|v| v.rule == 81 && v.owner == "sync crates/repo-state/src/chain/read_folder_lineage.rs:6");
        if got != want || !owned {
            failed.push(format!("{row}: {verdicts:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
