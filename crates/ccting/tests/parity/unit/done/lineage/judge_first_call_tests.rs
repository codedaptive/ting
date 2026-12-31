// codechi:test zut
use crate::done::lineage::{judge_first_call, LineageRun};
use crate::done::RuleOutcome::{self, Fail, Pass};

const SERVER: &str = "server crates/server-host/src/protocol/cli_root.rs:127";
const RECORDED: &str = "recorded: the build finished before a status could be taken";
const NO_BUILDING: &str = "recorded: no building answer came before the level was ready";
const JOB: &str = "2026-12-24T10:00:00Z job start index /w/run/levels/1-l1";

#[test]
fn zut_judge_first_call() {
    let mut failed = Vec::new();
    for (row, facts, want) in [
        (
            "all four present",
            vec![
                ("shape_levels", "2"),
                ("first_call_exit_1", "75"),
                ("status_building_1", "taken exit 75"),
                ("ready_exit_1", "0"),
                ("builder_line_1", JOB),
            ],
            vec![
                ("r/first-call/level-1", Pass, SERVER),
                ("r/first-call/level-1/builder", Pass, SERVER),
                ("r/first-call/level-1/building-status", Pass, SERVER),
                ("r/first-call/level-1/ready", Pass, SERVER),
            ],
        ),
        ("first answer exit 0", vec![("shape_levels", "2"), ("first_call_exit_1", "0")], vec![
            ("r/first-call/level-1", Fail("first answer exit 0, want 75: rule 39's building note".into()), SERVER),
            ("r/first-call/level-1/building-status", Fail("no building-status record".into()), SERVER),
            ("r/first-call/level-1/ready", Fail("no ready answer".into()), SERVER),
        ]),
        (
            "first answer exit 0 without the level's name",
            vec![
                ("shape_levels", "2"),
                ("first_call_exit_1", "0 without parityLineage1"),
                ("status_building_1", "not taken: no building answer before ready"),
                ("ready_exit_1", "0"),
                ("builder_line_1", JOB),
            ],
            vec![
                ("r/first-call/level-1", Fail("first answer exit 0 without parityLineage1, want 75: rule 39's building note".into()), SERVER),
                ("r/first-call/level-1/builder", Pass, SERVER),
                ("r/first-call/level-1/building-status", Pass, NO_BUILDING),
                ("r/first-call/level-1/ready", Pass, SERVER),
            ],
        ),
        (
            "status while building not 75",
            vec![("shape_levels", "2"), ("first_call_exit_1", "75"), ("status_building_1", "taken exit 1"), ("broke", "x")],
            vec![
                ("r/first-call/level-1", Pass, SERVER),
                (
                    "r/first-call/level-1/building-status",
                    Fail("building status exit 1, want 75: rule 39's building note".into()),
                    SERVER,
                ),
            ],
        ),
        (
            "no builder line",
            vec![
                ("shape_levels", "2"),
                ("first_call_exit_1", "75"),
                ("status_building_1", "taken exit 75"),
                ("ready_exit_1", "0"),
                ("builder_line_1", ""),
            ],
            vec![
                ("r/first-call/level-1", Pass, SERVER),
                (
                    "r/first-call/level-1/builder",
                    Fail("no builder job start line for the level's own build".into()),
                    SERVER,
                ),
                ("r/first-call/level-1/building-status", Pass, SERVER),
                ("r/first-call/level-1/ready", Pass, SERVER),
            ],
        ),
        (
            "building status not taken because the build was done",
            vec![
                ("shape_levels", "2"),
                ("first_call_exit_1", "0"),
                ("status_building_1", "not taken: ready at first call"),
                ("ready_exit_1", "0"),
                ("builder_line_1", JOB),
            ],
            vec![
                ("r/first-call/level-1", Fail("first answer exit 0, want 75: rule 39's building note".into()), SERVER),
                ("r/first-call/level-1/builder", Pass, SERVER),
                ("r/first-call/level-1/building-status", Pass, RECORDED),
                ("r/first-call/level-1/ready", Pass, SERVER),
            ],
        ),
        (
            "a broke run skips absent levels",
            vec![
                ("shape_levels", "4"),
                ("first_call_exit_1", "75"),
                ("status_building_1", "taken exit 75"),
                ("ready_exit_1", "0"),
                ("builder_line_1", JOB),
                ("first_call_exit_2", "75"),
                ("status_building_2", "taken exit 75"),
                ("not_ready", "level_2 900"),
                ("broke", "level_2: not ready after 900 seconds"),
            ],
            vec![
                ("r/first-call/level-1", Pass, SERVER),
                ("r/first-call/level-1/builder", Pass, SERVER),
                ("r/first-call/level-1/building-status", Pass, SERVER),
                ("r/first-call/level-1/ready", Pass, SERVER),
                ("r/first-call/level-2", Pass, SERVER),
                ("r/first-call/level-2/building-status", Pass, SERVER),
            ],
        ),
    ] {
        let run = LineageRun {
            name: "r".into(),
            facts: facts.into_iter().map(|(key, value)| (key.into(), value.into())).collect(),
            steps: vec![],
            guidance: vec![],
            ninth: vec![],
            parent_moves: vec![],
        };
        let verdicts = judge_first_call(&run);
        let got: Vec<(&str, RuleOutcome, &str)> =
            verdicts.iter().map(|v| (v.answer.as_str(), v.outcome.clone(), v.owner.as_str())).collect();
        if got != want || verdicts.iter().any(|v| v.rule != 39) {
            failed.push(format!("{row}: {verdicts:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
