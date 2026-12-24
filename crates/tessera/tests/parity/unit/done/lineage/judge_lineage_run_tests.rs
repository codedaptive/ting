// codechi:test zut
use crate::done::lineage::{judge_lineage_run, LineageRun};
use crate::done::RuleOutcome::{Fail, Pass};

#[test]
fn zut_judge_lineage_run() {
    let mut run = LineageRun { name: "r".into(), facts: vec![], steps: vec![], guidance: vec![] };
    let empty = judge_lineage_run(&run, "");
    assert_eq!(empty.len(), 1);
    assert_eq!(empty[0].outcome, Fail("no answers".into()));
    run.facts = vec![("broke".into(), "clone".into()), ("broke".into(), "stop".into())];
    let broken = judge_lineage_run(&run, "");
    assert_eq!(broken.len(), 2);
    for (v, why) in broken.iter().zip(["clone", "stop"]) {
        assert_eq!(v.answer, "r/run");
        assert_eq!(v.rule, 11);
        assert_eq!(v.outcome, Fail(why.into()));
    }
    run.facts = vec![];
    let layers = "Index: abc write 1\n".repeat(8);
    run.steps.push(("r/edit/add/query".into(), format!("/deep/a\n{layers}--- exit 0 ---\n"), "/flat/a\n--- exit 0 ---\n".into()));
    for (key, value, why) in [
        ("ting_root", "/deep", "missing ting_root"),
        ("expected_root", "/flat", "missing expected_root"),
        ("watch", "vcs", "missing watch"),
        ("levels", "8", "missing levels"),
    ] {
        let missing = judge_lineage_run(&run, "");
        assert_eq!(missing.len(), 1);
        assert_eq!(missing[0].outcome, Fail(why.into()));
        run.facts.push((key.into(), value.into()));
    }
    let steps = judge_lineage_run(&run, "");
    assert_eq!(steps.len(), 1);
    assert_eq!(steps[0].answer, "r/edit/add/query");
    assert_eq!(steps[0].outcome, Pass);
    run.facts.push(("edited edit/add".into(), "parity-lineage/Level0.swift".into()));
    run.steps[0].1 =
        format!("/deep/old\nMay be missing edges: stale\nStale: parity-lineage/Level0.swift\n{layers}--- exit 0 ---\n");
    let stale = judge_lineage_run(&run, "");
    assert_eq!(stale.len(), 1);
    assert_eq!(stale[0].outcome, Pass);
    assert_eq!(stale[0].owner, "not reconciled in time: sync crates/index/src/overlay/sync_overlay.rs:87");
    run.facts.push(("branches".into(), "lineage-develop lineage-zone".into()));
    run.guidance.push(("prompt-hook".into(), "--- exit 0 ---\n".into()));
    let guidance = judge_lineage_run(&run, "");
    assert_eq!(guidance.len(), 7);
    assert!(guidance.iter().any(|v| v.answer == "r/guidance/prompt-hook" && v.outcome == Pass));
    run.guidance.clear();
    run.facts = vec![("levels".into(), "9".into()), ("branches".into(), "lineage-develop lineage-zone".into())];
    let missing = judge_lineage_run(&run, "");
    assert_eq!(missing.len(), 7);
    assert!(missing.iter().all(|v| v.rule == 81 && v.outcome == Fail("no answer".into())));
    run.facts.truncate(1);
    let unbranched = judge_lineage_run(&run, "");
    assert_eq!(unbranched.len(), 8);
    assert!(unbranched.iter().any(|v| v.answer == "r/run" && v.outcome == Fail("missing branches".into())));
}
