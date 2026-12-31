// codechi:test zut
use crate::done::lineage::{judge_broke, LineageRun};
use crate::done::RuleOutcome::{self, Fail, NotRun};

#[test]
fn zut_judge_broke() {
    let timeout = "level_3: not ready after 900 seconds";
    let sparse =
        "NOT READY: sparse-not-ready (sync's open defect) at level_3 of layout sparse after 900 seconds; not rerun";
    let given =
        "NOT READY: sparse-not-ready (sync's open defect) at level_3 of layout given after 900 seconds; not rerun";
    let mut failed = Vec::new();
    for (row, facts, want) in [
        (
            "plain timeout stays FAIL",
            vec![("layout", "plain"), ("not_ready", "level_3 900"), ("broke", timeout)],
            vec![Fail(timeout.into())],
        ),
        (
            "sparse timeout is NOT READY",
            vec![("layout", "sparse"), ("not_ready", "level_3 900"), ("broke", timeout)],
            vec![NotRun(sparse.into())],
        ),
        (
            "given timeout is NOT READY",
            vec![("layout", "given"), ("not_ready", "level_3 900"), ("broke", timeout)],
            vec![NotRun(given.into())],
        ),
        (
            "sparse other level stays FAIL",
            vec![("layout", "sparse"), ("not_ready", "level_3 900"), ("broke", timeout), ("broke", "level_31: attach")],
            vec![NotRun(sparse.into()), Fail("level_31: attach".into())],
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
        let verdicts = judge_broke(&run);
        let got: Vec<RuleOutcome> = verdicts.iter().map(|v| v.outcome.clone()).collect();
        let owned = verdicts.iter().all(|v| {
            v.rule == 11 && v.answer == "r/run" && v.owner == "sync crates/index/src/overlay/sync_overlay.rs:87"
        });
        if got != want || !owned {
            failed.push(format!("{row}: {verdicts:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
