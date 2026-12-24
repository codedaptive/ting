// codechi:test zut
use crate::done::lineage::{judge_lineage_run, LineageRun};
use crate::done::RuleOutcome::{Fail, NotRun, Pass};
use crate::done::RuleVerdict;

fn pairs(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    rows.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
}

fn first_calls(levels: std::ops::Range<usize>) -> Vec<(String, String)> {
    let job = "2026-12-24T10:00:00Z job start index /w/run/levels/1-l1";
    levels
        .flat_map(|k| {
            [
                ("first_call_exit", "75"),
                ("status_building", "taken exit 75"),
                ("ready_exit", "0"),
                ("builder_line", job),
            ]
            .map(|(key, value)| (format!("{key}_{k}"), value.to_owned()))
        })
        .collect()
}

fn without_first_calls(verdicts: Vec<RuleVerdict>) -> Vec<RuleVerdict> {
    verdicts.into_iter().filter(|v| !v.answer.starts_with("r/first-call/")).collect()
}

#[test]
fn zut_judge_lineage_run() {
    let mut run = LineageRun {
        name: "r".into(),
        facts: vec![],
        steps: vec![],
        guidance: vec![],
        ninth: vec![],
        parent_moves: vec![],
    };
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
    run.facts = vec![("shape_levels".into(), "9".into()), ("branches".into(), "lineage-develop lineage-zone".into())];
    let missing = without_first_calls(judge_lineage_run(&run, ""));
    assert_eq!(missing.len(), 19, "{missing:#?}");
    let answers: Vec<_> = missing.iter().filter(|v| v.answer.starts_with("r/guidance/")).collect();
    assert_eq!(answers.len(), 7, "{missing:#?}");
    assert!(answers.iter().all(|v| v.rule == 81 && v.outcome == Fail("no answer".into())));
    run.facts.truncate(1);
    let unbranched = without_first_calls(judge_lineage_run(&run, ""));
    assert_eq!(unbranched.len(), 20, "{unbranched:#?}");
    assert!(unbranched.iter().any(|v| v.answer == "r/run" && v.outcome == Fail("missing branches".into())));

    let names = ["develop", "l1", "l2", "l3", "l4", "l5", "l6", "l7", "request"];
    let mut facts = pairs(&[
        ("shape_levels", "9"),
        ("attach", "vcs-parent"),
        ("ting_root", "/w/run/levels/8-request"),
        ("depth_read", "refused"),
    ]);
    facts.push(("branches".into(), names.map(|name| format!("lineage-{name}")).join(" ")));
    facts.extend((1..=8).map(|n| (format!("depth_level_{n}"), n.to_string())));
    facts.extend((2..=9).map(|n| (format!("parent_level_{n}"), format!("lineage-{}", names[n - 2]))));
    facts.extend(first_calls(1..8));
    let commands = ["query", "callers", "explore", "status", "prompt-hook", "call-status", "call-search"];
    let listing = "state/builder.log\t10\taa\nclone/.ccting/index.db\t20\tbb\n";
    let ninth = LineageRun {
        name: "r".into(),
        facts,
        steps: vec![],
        guidance: commands.map(|command| (command.to_owned(), "--- exit 0 ---\n".to_owned())).into(),
        ninth: pairs(&[("after.tsv", listing), ("before.tsv", listing), ("builder.log", "")]),
        parent_moves: vec![],
    };
    let judged = judge_lineage_run(&ninth, "");
    assert_eq!(judged.len(), 55, "{judged:#?}");
    for (prefix, count, all_pass) in [
        ("r/guidance/", 7, false),
        ("r/depth/level-", 8, true),
        ("r/parent/level-", 8, true),
        ("r/ninth/", 3, true),
        ("r/first-call/level-", 28, true),
        ("r/parent-moves", 1, false),
    ] {
        let rows: Vec<_> = judged.iter().filter(|v| v.answer.starts_with(prefix)).collect();
        assert_eq!(rows.len(), count, "{prefix}");
        assert!(!all_pass || rows.iter().all(|v| v.outcome == Pass), "{prefix}: {rows:#?}");
    }

    let sparse = LineageRun {
        name: "r".into(),
        facts: pairs(&[
            ("layout", "sparse"),
            ("not_ready", "level_2 900"),
            ("broke", "level_2: not ready after 900 seconds"),
        ]),
        steps: vec![],
        guidance: vec![],
        ninth: vec![],
        parent_moves: vec![],
    };
    let not_ready = judge_lineage_run(&sparse, "");
    assert_eq!(not_ready.len(), 1, "{not_ready:#?}");
    assert!(matches!(&not_ready[0].outcome, NotRun(why) if why.starts_with("NOT READY")), "{not_ready:#?}");

    for (case, stage, ninth, total) in [
        ("sparse timeout at level_3", 3, vec![], 15),
        ("sparse timeout at the ninth level", 8, pairs(&[("before.tsv", listing)]), 45),
    ] {
        let mut facts = pairs(&[("shape_levels", "9"), ("layout", "sparse"), ("attach", "vcs-parent")]);
        facts.push(("branches".into(), names.map(|name| format!("lineage-{name}")).join(" ")));
        facts.push(("not_ready".into(), format!("level_{stage} 900")));
        facts.push(("broke".into(), format!("level_{stage}: not ready after 900 seconds")));
        facts.extend((1..=stage).map(|n| (format!("depth_level_{n}"), n.to_string())));
        facts.extend((2..=stage + 1).map(|n| (format!("parent_level_{n}"), format!("lineage-{}", names[n - 2]))));
        facts.extend(first_calls(1..stage.min(8)));
        let run =
            LineageRun { name: "r".into(), facts, steps: vec![], guidance: vec![], ninth, parent_moves: vec![] };
        let judged = judge_lineage_run(&run, "");
        assert_eq!(judged.len(), total, "{case}: {judged:#?}");
        assert_eq!(judged[0].answer, "r/run", "{case}");
        assert!(matches!(&judged[0].outcome, NotRun(why) if why.starts_with("NOT READY")), "{case}: {judged:#?}");
        assert!(
            judged[1..].iter().all(|v| v.outcome == Pass
                && ["r/depth/level-", "r/parent/level-", "r/first-call/level-"]
                    .iter()
                    .any(|prefix| v.answer.starts_with(prefix))),
            "{case}: {judged:#?}"
        );
    }

    let moved = LineageRun {
        name: "r".into(),
        facts: pairs(&[("shape_levels", "4"), ("parent_moves_commit", "abc123")]),
        steps: vec![],
        guidance: vec![],
        ninth: vec![],
        parent_moves: vec![],
    };
    let answers: Vec<String> = judge_lineage_run(&moved, "")
        .into_iter()
        .map(|v| v.answer)
        .filter(|answer| answer.starts_with("r/parent-moves"))
        .collect();
    assert_eq!(answers, ["r/parent-moves/pins", "r/parent-moves/not-seen", "r/parent-moves/builder-log"]);
}
