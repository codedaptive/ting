// codechi:test zut
use crate::done::lineage::{compare_cell, LineageRun};
use crate::done::RuleOutcome::{Fail, NotRun, Pass};
use crate::done::RuleVerdict;

#[test]
fn zut_compare_cell() {
    let steps = [
        "r/edit/edited/query",
        "r/level-1/head-fresh/callers",
        "r/level-1/head-fresh/query",
        "r/level-2/head-fresh/query",
    ];
    let (fail, not_run) = (Fail("x".into()), NotRun("y".into()));
    let mut failed = Vec::new();
    for (case, shape_levels, n, rows, want) in [
        ("over the ceiling", "9", 1, vec![(steps[2], Pass)], "-"),
        ("all pass", "3", 1, vec![(steps[1], Pass), (steps[2], Pass), (steps[3], fail.clone())], "PASS 2"),
        ("a fail outranks a not run", "3", 1, vec![(steps[1], not_run.clone()), (steps[2], fail.clone())], "FAIL 1 of 2"),
        ("a not run outranks a pass", "3", 1, vec![(steps[1], not_run), (steps[2], Pass)], "NOT RUN 1 of 2"),
        ("a case with no answer", "3", 2, vec![("r/level-2/head-fresh/explore", fail.clone()), (steps[3], Pass)], "FAIL 1 of 2"),
        ("other verdicts only", "3", 2, vec![("r/run", fail.clone()), ("r/depth/level-2", Pass), (steps[2], Pass)], "not run"),
        ("level k takes the other cases", "3", 3, vec![(steps[0], Pass), (steps[2], fail.clone())], "PASS 1"),
        ("level k takes its own head-fresh answers", "3", 3, vec![("r/level-3/head-fresh/query", fail), (steps[0], Pass)], "FAIL 1 of 2"),
    ] {
        let run = LineageRun {
            name: "r".into(),
            facts: vec![("shape_levels".into(), shape_levels.into())],
            steps: steps.map(|id| (id.to_owned(), String::new(), String::new())).into(),
            guidance: vec![],
            ninth: vec![],
            parent_moves: vec![],
        };
        let verdicts: Vec<RuleVerdict> = rows
            .into_iter()
            .map(|(id, outcome)| RuleVerdict { rule: 11, answer: id.into(), line: None, outcome, owner: "o".into() })
            .collect();
        let got = compare_cell(&run, &verdicts, n);
        if got != want {
            failed.push(format!("{case}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
