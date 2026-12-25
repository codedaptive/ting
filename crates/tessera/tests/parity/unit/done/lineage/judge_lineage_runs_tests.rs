// codechi:test zut
use crate::done::lineage::{judge_lineage_runs, LineageRun};
use crate::done::RuleOutcome::Fail;
use crate::done::RuleVerdict;

#[test]
fn zut_judge_lineage_runs() {
    assert_eq!(judge_lineage_runs(&[]), [RuleVerdict {
        rule: 11,
        answer: "done-16/runs".into(),
        line: None,
        outcome: Fail("no lineage runs".into()),
        owner: "parity crates/tessera/tests/parity/scenarios/lineage/run-shape.sh".into(),
    }]);
    let runs = ["b", "a"].map(|name| LineageRun {
        name: name.into(),
        facts: vec![("broke".into(), format!("stop {name}"))],
        steps: vec![],
        guidance: vec![],
        ninth: vec![],
        parent_moves: vec![],
    });
    let judged: Vec<_> = judge_lineage_runs(&runs).into_iter().map(|v| (v.answer, v.outcome)).collect();
    assert_eq!(judged, [("b/run".into(), Fail("stop b".into())), ("a/run".into(), Fail("stop a".into()))]);
}
