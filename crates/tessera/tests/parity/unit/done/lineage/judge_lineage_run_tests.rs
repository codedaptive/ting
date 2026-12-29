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
    let empty = judge_lineage_run(&run);
    assert_eq!(empty.len(), 2, "{empty:#?}");
    for (v, why) in empty.iter().zip(["missing seconds_total", "no answers"]) {
        assert_eq!(v.answer, "r/run");
        assert_eq!(v.rule, 11);
        assert_eq!(v.outcome, Fail(why.into()));
        assert_eq!(v.owner, "sync crates/index/src/overlay/sync_overlay.rs:87");
    }
    run.facts = vec![("broke".into(), "clone".into()), ("broke".into(), "stop".into())];
    let broken = judge_lineage_run(&run);
    assert_eq!(broken.len(), 2);
    for (v, why) in broken.iter().zip(["clone", "stop"]) {
        assert_eq!(v.answer, "r/run");
        assert_eq!(v.rule, 11);
        assert_eq!(v.outcome, Fail(why.into()));
    }
    run.facts = pairs(&[("seconds_total", "60")]);
    let layers = "Index: abc write 1\n".repeat(8);
    run.steps.push(("r/edit/add/query".into(), format!("/deep/a\n{layers}--- exit 0 ---\n"), "/flat/a\n--- exit 0 ---\n".into()));
    for (key, value, why) in [
        ("ting_root", "/deep", "missing ting_root"),
        ("expected_root", "/flat", "missing expected_root"),
        ("watch", "vcs", "missing watch"),
        ("levels", "8", "missing levels"),
    ] {
        let missing = judge_lineage_run(&run);
        assert_eq!(missing.len(), 1);
        assert_eq!(missing[0].outcome, Fail(why.into()));
        run.facts.push((key.into(), value.into()));
    }
    let steps = judge_lineage_run(&run);
    assert_eq!(steps.len(), 64, "{steps:#?}");
    assert_eq!(steps[0].answer, "r/edit/add/query");
    assert_eq!(steps[0].outcome, Pass);
    run.facts.push(("edited edit/add".into(), "parity-lineage/Level0.swift".into()));
    run.steps[0].1 =
        format!("/deep/old\nMay be missing edges: stale\nStale: parity-lineage/Level0.swift\n{layers}--- exit 0 ---\n");
    let stale = judge_lineage_run(&run);
    assert_eq!(stale.len(), 64, "{stale:#?}");
    assert_eq!(stale[0].outcome, Pass);
    assert_eq!(stale[0].owner, "not reconciled in time: sync crates/index/src/overlay/sync_overlay.rs:87");
    run.facts.push(("branches".into(), "lineage-develop lineage-zone".into()));
    run.guidance.push(("prompt-hook".into(), "--- exit 0 ---\n".into()));
    let guidance = judge_lineage_run(&run);
    assert_eq!(guidance.len(), 7);
    assert!(guidance.iter().any(|v| v.answer == "r/guidance/prompt-hook" && v.outcome == Pass));
    run.guidance.clear();
    run.facts =
        pairs(&[("shape_levels", "9"), ("seconds_total", "60"), ("branches", "lineage-develop lineage-zone")]);
    let missing = without_first_calls(judge_lineage_run(&run));
    assert_eq!(missing.len(), 28, "{missing:#?}");
    let answers: Vec<_> = missing.iter().filter(|v| v.answer.starts_with("r/guidance/")).collect();
    assert_eq!(answers.len(), 7, "{missing:#?}");
    assert!(answers.iter().all(|v| v.rule == 81 && v.outcome == Fail("no answer".into())));
    run.facts.truncate(2);
    let unbranched = without_first_calls(judge_lineage_run(&run));
    assert_eq!(unbranched.len(), 29, "{unbranched:#?}");
    assert!(unbranched.iter().any(|v| v.answer == "r/run" && v.outcome == Fail("missing branches".into())));
    run.facts = pairs(&[("levels", "2"), ("branches", "zone/z req/z/r2")]);
    let status = r#"{"initialized":true,"lineage":[
{"branch":"zone/z","parent":null,"scopeDigest":"s","newest":{"id":"1111111111111111111111111111111111111111111111111111111111111111","commit":"c1","state":"published"},"inProgress":null,"pinned":{"id":"1111111111111111111111111111111111111111111111111111111111111111","commit":"c1","state":"published"}}
],"indexState":[{"folder":"/w/L2","writes":1,"generation":1},{"folder":"zone/z","writes":1,"graph":"1111111111111111111111111111111111111111111111111111111111111111"}]}"#;
    for (stdout, outcome) in [
        (status.to_owned(), Pass),
        (
            status.replace(r#""parent":null"#, r#""parent":"x""#),
            Fail("level 2 entry 1 parent: x, want null (trunk)".into()),
        ),
    ] {
        run.steps =
            vec![("r/level-2/head-fresh/status".into(), format!("{stdout}\n--- exit 0 ---\n"), String::new())];
        let mut lineage = judge_lineage_run(&run);
        lineage.retain(|v| v.rule == 10);
        assert_eq!(
            lineage,
            [RuleVerdict {
                rule: 10,
                answer: "r/lineage/level-2/head-fresh".into(),
                line: None,
                outcome,
                owner: "server crates/cli-index/src/status_command/lineage_json.rs:4".into(),
            }]
        );
    }

    let names = ["develop", "l1", "l2", "l3", "l4", "l5", "l6", "l7", "request"];
    let mut facts = pairs(&[
        ("shape_levels", "9"),
        ("trunk", "lineage-develop"),
        ("seconds_total", "60"),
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
    let judged = judge_lineage_run(&ninth);
    assert_eq!(judged.len(), 56, "{judged:#?}");
    for (prefix, count, all_pass) in [
        ("r/guidance/", 7, false),
        ("r/depth/level-", 8, true),
        ("r/parent/level-", 9, true),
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
    let not_ready = judge_lineage_run(&sparse);
    assert_eq!(not_ready.len(), 1, "{not_ready:#?}");
    assert!(matches!(&not_ready[0].outcome, NotRun(why) if why.starts_with("NOT READY")), "{not_ready:#?}");

    for (case, stage, ninth, total) in [
        ("sparse timeout at level_3", 3, vec![], 16),
        ("sparse timeout at the ninth level", 8, pairs(&[("before.tsv", listing)]), 46),
    ] {
        let mut facts = pairs(&[("shape_levels", "9"), ("layout", "sparse"), ("trunk", "lineage-develop")]);
        facts.push(("branches".into(), names.map(|name| format!("lineage-{name}")).join(" ")));
        facts.push(("not_ready".into(), format!("level_{stage} 900")));
        facts.push(("broke".into(), format!("level_{stage}: not ready after 900 seconds")));
        facts.extend((1..=stage).map(|n| (format!("depth_level_{n}"), n.to_string())));
        facts.extend((2..=stage + 1).map(|n| (format!("parent_level_{n}"), format!("lineage-{}", names[n - 2]))));
        facts.extend(first_calls(1..stage.min(8)));
        let run =
            LineageRun { name: "r".into(), facts, steps: vec![], guidance: vec![], ninth, parent_moves: vec![] };
        let judged = judge_lineage_run(&run);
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

    let status_failed = LineageRun {
        name: "r".into(),
        facts: pairs(&[
            ("seconds_total", "60"),
            ("head_status_level_4", "exit 1, answer in level-4/fresh-status.txt"),
        ]),
        steps: vec![],
        guidance: vec![],
        ninth: vec![],
        parent_moves: vec![],
    };
    let mut head_status = judge_lineage_run(&status_failed);
    head_status.retain(|v| v.answer.starts_with("r/level-4/"));
    assert_eq!(
        head_status,
        [RuleVerdict {
            rule: 11,
            answer: "r/level-4/head-fresh/fresh-status".into(),
            line: None,
            outcome: Fail("exit 1, answer in level-4/fresh-status.txt".into()),
            owner: "sync crates/index/src/overlay/sync_overlay.rs:87".into(),
        }]
    );

    let answer = |id: &str, folder: &str, levels: usize| {
        let layers = "Index: abc write 1\n".repeat(levels);
        (id.to_owned(), format!("/w/{folder}/a\n{layers}--- exit 0 ---\n"), format!("/v/{folder}/a\n--- exit 0 ---\n"))
    };
    let level_2 = [
        "r/level-2/head-fresh/query",
        "r/level-2/head-fresh/callers-root",
        "r/level-2/head-fresh/callers-callee",
        "r/level-2/head-fresh/explore",
        "r/level-2/head-fresh/node",
        "r/level-2/head-fresh/callees",
        "r/level-2/head-fresh/impact",
        "r/level-2/head-fresh/files",
        "r/level-2/head-fresh/status",
    ];
    let level_3 = [
        "r/level-3/head-fresh/query",
        "r/level-3/head-fresh/callers-root",
        "r/level-3/head-fresh/callers-callee",
        "r/level-3/head-fresh/explore",
        "r/level-3/head-fresh/node",
        "r/level-3/head-fresh/callees",
        "r/level-3/head-fresh/impact",
        "r/level-3/head-fresh/files",
        "r/level-3/head-fresh/status",
    ];
    let level_4 = [
        "r/level-4/head-fresh/query",
        "r/level-4/head-fresh/callers-root",
        "r/level-4/head-fresh/callers-callee",
        "r/level-4/head-fresh/explore",
        "r/level-4/head-fresh/node",
        "r/level-4/head-fresh/callees",
        "r/level-4/head-fresh/impact",
        "r/level-4/head-fresh/files",
        "r/level-4/head-fresh/status",
    ];
    for (case, layout, no_fact, no_steps, bad, why, total) in [
        ("every level by its own roots and depth", "", "", &level_2[..0], &level_2[..0], "", 28),
        ("no ting root", "", "ting_root_level_2", &level_2[..0], &level_2[..], "missing ting_root_level_2", 28),
        (
            "no expected root",
            "",
            "expected_root_level_3",
            &level_2[..0],
            &level_3[..],
            "missing expected_root_level_3",
            28,
        ),
        ("missing node", "", "", &level_2[4..5], &level_2[4..5], "no answer", 28),
        ("missing status", "", "", &level_2[8..9], &level_2[8..9], "no answer", 28),
        ("no level 2 answers", "", "", &level_2[..], &level_2[..], "no answer", 28),
        ("given with no level k answers", "given", "", &level_2[..0], &level_4[..], "no answer", 37),
    ] {
        let mut run = LineageRun {
            name: "r".into(),
            facts: pairs(&[
                ("layout", layout),
                ("seconds_total", "60"),
                ("watch", "vcs"),
                ("levels", "4"),
                ("ting_root", "/w/four"),
                ("expected_root", "/v/four"),
                ("ting_root_level_1", "/w/one"),
                ("expected_root_level_1", "/v/one"),
                ("ting_root_level_2", "/w/two"),
                ("expected_root_level_2", "/v/two"),
                ("ting_root_level_3", "/w/three"),
                ("expected_root_level_3", "/v/three"),
            ]),
            steps: vec![
                answer("r/edit/edited/query", "four", 4),
                answer("r/level-1/head-fresh/query", "one", 1),
                answer("r/level-1/head-fresh/callers-root", "one", 1),
                answer("r/level-1/head-fresh/callers-callee", "one", 1),
                answer("r/level-1/head-fresh/explore", "one", 1),
                answer("r/level-1/head-fresh/node", "one", 1),
                answer("r/level-1/head-fresh/callees", "one", 1),
                answer("r/level-1/head-fresh/impact", "one", 1),
                answer("r/level-1/head-fresh/files", "one", 1),
                answer("r/level-1/head-fresh/status", "one", 1),
            ],
            guidance: vec![],
            ninth: vec![],
            parent_moves: vec![],
        };
        run.steps.extend(level_2.map(|id| answer(id, "two", 2)));
        run.steps.extend(level_3.map(|id| answer(id, "three", 3)));
        run.facts.retain(|(key, _)| key != no_fact);
        run.steps.retain(|(id, _, _)| !no_steps.contains(&id.as_str()));
        let judged = judge_lineage_run(&run);
        assert_eq!(judged.len(), total, "{case}: {judged:#?}");
        let failed: Vec<_> = judged.iter().filter(|v| v.outcome != Pass).collect();
        assert_eq!(failed.iter().map(|v| v.answer.as_str()).collect::<Vec<_>>(), bad, "{case}: {judged:#?}");
        for v in failed {
            assert_eq!(v.rule, 11, "{case}");
            assert_eq!(v.outcome, Fail(why.into()), "{case}");
            assert_eq!(v.owner, "parity crates/tessera/tests/parity/scenarios/lineage/level_compare.sh", "{case}");
        }
    }
}
