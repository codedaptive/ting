// codechi:test zut
use crate::done::lineage::{render_lineage_report, LineageRun};
use crate::done::RuleOutcome::{self, Fail, NotRun, Pass};
use crate::done::RuleVerdict;

const FOUR: [&str; 4] = ["develop", "zone", "sub-zone", "request"];
const EIGHT: [&str; 8] = ["develop", "l1", "l2", "l3", "l4", "l5", "l6", "request"];
const NINE: [&str; 9] = ["develop", "l1", "l2", "l3", "l4", "l5", "l6", "l7", "request"];

fn run(shape: &str, names: &[&str]) -> LineageRun {
    corpus_run("ting", shape, names)
}

fn corpus_run(corpus: &str, shape: &str, names: &[&str]) -> LineageRun {
    let (layout, _) = shape.split_once('-').unwrap();
    let mut facts: Vec<(String, String)> = [
        ("layout", layout.to_owned()),
        ("shape", shape.to_owned()),
        ("corpus", corpus.to_owned()),
        ("run_id", format!("R-{shape}")),
        ("trunk", "lineage-develop".to_owned()),
        ("shape_levels", names.len().to_string()),
        ("branches", names.iter().map(|name| format!("lineage-{name} ")).collect::<String>()),
        ("depth_read", if names.len() > 8 { "refused" } else { "index-state" }.to_owned()),
    ]
    .map(|(key, value)| (key.to_owned(), value))
    .into();
    facts.extend((2..=names.len()).map(|n| (format!("parent_level_{n}"), format!("lineage-{}", names[n - 2]))));
    facts.extend((1..=names.len().min(8)).map(|n| (format!("depth_level_{n}"), n.to_string())));
    LineageRun {
        name: format!("{corpus}-{shape}"),
        facts,
        steps: vec![],
        guidance: vec![],
        ninth: vec![],
        parent_moves: vec![],
    }
}

fn verdict(shape: &str, outcome: RuleOutcome) -> RuleVerdict {
    RuleVerdict { rule: 81, answer: format!("ting-{shape}/depth/level-1"), line: None, outcome, owner: "o".into() }
}

#[test]
fn zut_render_lineage_report() {
    let mut all = [run("plain-4", &FOUR), run("plain-8", &EIGHT), run("plain-9", &NINE), run("sparse-4", &FOUR)];
    all[1].facts.retain(|(key, _)| key != "parent_level_5");
    all[1].facts.iter_mut().find(|(key, _)| key == "depth_level_8").unwrap().1 = "7".into();
    all[1].facts.extend(
        [
            ("first_call_exit_1", "0 without parityLineage1"),
            ("status_building_1", "not taken: no building answer before ready"),
            ("ready_exit_1", "0"),
            ("builder_line_1", "2026-12-24T10:00:00Z job start index /w/ting-plain-8/levels/1-l1"),
        ]
        .map(|(key, value)| (key.to_owned(), value.to_owned())),
    );
    let no_eight = [run("plain-4", &FOUR), run("plain-9", &NINE)];
    let mut called = [run("plain-4", &FOUR)];
    called[0].facts.extend(
        [
            ("first_call_exit_1", "75"),
            ("status_building_1", "taken exit 75"),
            ("ready_exit_1", "0"),
            ("builder_line_1", "2026-12-24T10:00:00Z job start index /w/ting-plain-4/levels/1-zone"),
            ("first_call_exit_2", "0"),
            ("not_read_in_time_level_3", "2"),
            ("status_building_2", "not taken: ready at first call"),
            ("ready_exit_2", "0"),
            ("builder_line_2", ""),
            ("first_call_exit_3", "75"),
            ("status_building_3", "taken exit 1"),
            ("ready_exit_3", "0"),
            ("builder_line_3", "2026-12-24T10:00:00Z job start index /w/ting-plain-4/levels/3-request"),
        ]
        .map(|(key, value)| (key.to_owned(), value.to_owned())),
    );
    let mut moved = [run("plain-4", &FOUR)];
    moved[0].facts.extend(
        [
            ("parent_moves_child", "/w/ting-plain-4/levels/3-request"),
            ("parent_moves_parent", "/w/ting-plain-4/levels/2-sub-zone"),
            ("parent_moves_branch", "lineage-sub-zone"),
            ("parent_moves_commit", "abc123"),
        ]
        .map(|(key, value)| (key.to_owned(), value.to_owned())),
    );
    let mut large = [
        run("plain-4", &FOUR),
        corpus_run("large", "plain-8", &EIGHT),
        corpus_run("large", "plain-9", &NINE),
        corpus_run("large", "plain-4", &FOUR),
    ];
    large[3].facts.extend(
        [("rss_peak_kb_level_1", "2048"), ("rss_peak_kb_level_2", "1000000"), ("rss_peak_kb_level_3", "700")]
            .map(|(key, value)| (key.to_owned(), value.to_owned())),
    );
    let mut compared = [run("plain-4", &FOUR)];
    let answers = [
        ("ting-plain-4/edit/edited/query", Pass),
        ("ting-plain-4/level-1/head-fresh/callers", Pass),
        ("ting-plain-4/level-1/head-fresh/query", Pass),
        ("ting-plain-4/level-2/head-fresh/callers", Pass),
        ("ting-plain-4/level-2/head-fresh/query", Fail("x".into())),
    ];
    compared[0].steps = answers.iter().map(|(id, _)| (id.to_string(), String::new(), String::new())).collect();
    let compares = answers
        .map(|(id, outcome)| RuleVerdict { rule: 11, answer: id.into(), line: None, outcome, owner: "o".into() });
    let with = |shape: &str, outcome: RuleOutcome| {
        let mut verdicts: Vec<RuleVerdict> = ["plain-4", "plain-8", "plain-9"].map(|s| verdict(s, Pass)).into();
        verdicts.push(verdict(shape, outcome));
        verdicts
    };
    let given = [run("given-4", &FOUR)];
    let not_ready = NotRun("NOT READY: sparse-not-ready (sync's open defect) at level_3 after 900 seconds; not rerun".into());
    for (case, layout, runs, verdicts, tokens, want) in [
        (
            "plain passes, the sparse run left out",
            "plain",
            &all[..],
            with("sparse-4", Fail("x".into())),
            vec![
                "# Lineage depth record: plain Git",
                "`git config branch.<branch>.ccvcslibParent`",
                "`git config ccvcslib.trunk`",
                "## ting-plain-4\n",
                "run R-plain-4 · corpus ting · shape plain-4 · trunk lineage-develop",
                "| level | branch | parent link | depth | first call | compare |\n|---|---|---|---|---|---|\n",
                "| 1 | lineage-develop | - | 1 (shape 1) | - | not run |",
                "| 4 | lineage-request | lineage-sub-zone | 4 (shape 4) | not recorded | not run |",
                "| 2 | lineage-l1 | lineage-develop | 2 (shape 2) | exit 0 without parityLineage1; builder line; \
                 no building answer before ready; ready | not run |",
                "| 5 | lineage-l4 | not read | 5 (shape 5) | not recorded | not run |",
                "| 8 | lineage-request | lineage-l6 | 7 (shape 8) | not recorded | not run |",
                "| 9 | lineage-request | lineage-l7 | refused | - | - |",
                "rule 81 ting-plain-9/depth/level-1: PASS",
                "Run verdict: PASS",
            ],
            "PASS",
        ),
        ("a plain run fails", "plain", &all[..], with("plain-8", Fail("x".into())), vec!["Run verdict: FAIL"], "FAIL"),
        ("a plain run not ready", "plain", &all[..], with("plain-9", not_ready), vec!["Run verdict: NOT READY"], "NOT READY"),
        ("no plain-8 run", "plain", &no_eight[..], with("plain-4", Pass), vec!["## ting-plain-9\n"], "INCOMPLETE: not run in this run: ting-plain-8"),
        (
            "first-call cells",
            "plain",
            &called[..],
            with("sparse-4", Fail("x".into())),
            vec![
                "| 2 | lineage-zone | lineage-develop | 2 (shape 2) | exit 75; builder line; \
                 status while building; ready |",
                "| 3 | lineage-sub-zone | lineage-zone | 3 (shape 3); notReadInTime 2 | exit 0; no builder line; \
                 no building status (build done first); ready |",
                "| exit 75; builder line; status exit 1, want 75; ready |",
            ],
            "INCOMPLETE: not run in this run: ting-plain-8, ting-plain-9",
        ),
        (
            "a sampled large run never stands in for ting",
            "plain",
            &large[..],
            with("sparse-4", Fail("x".into())),
            vec![
                "## large-plain-4\n\nrun R-plain-4 · corpus large · shape plain-4 · trunk lineage-develop\n\n\
                 | level | branch | parent link | depth | first call | compare | peak RSS |\n|---|---|---|---|---|---|---|\n\
                 | 1 | lineage-develop | - | 1 (shape 1) | - | not run | 2 MB |\n\
                 | 2 | lineage-zone | lineage-develop | 2 (shape 2) | not recorded | not run | 977 MB |\n\
                 | 3 | lineage-sub-zone | lineage-zone | 3 (shape 3) | not recorded | not run | 1 MB |\n\
                 | 4 | lineage-request | lineage-sub-zone | 4 (shape 4) | not recorded | not run | not sampled |\n",
                "## ting-plain-4\n\nrun R-plain-4 · corpus ting · shape plain-4 · trunk lineage-develop\n\n\
                 | level | branch | parent link | depth | first call | compare |\n|---|---|---|---|---|---|\n\
                 | 1 | lineage-develop | - | 1 (shape 1) | - | not run |\n",
            ],
            "INCOMPLETE: not run in this run: moot-plain-4, moot-plain-8, moot-plain-9, ting-plain-8, ting-plain-9",
        ),
        (
            "large runs alone never stand in for moot and ting",
            "plain",
            &large[1..],
            with("sparse-4", Fail("x".into())),
            vec!["## large-plain-8\n", "## large-plain-9\n"],
            "INCOMPLETE: not run in this run: moot-plain-4, moot-plain-8, moot-plain-9, ting-plain-4, ting-plain-8, ting-plain-9",
        ),
        (
            "parent moves line",
            "plain",
            &moved[..],
            with("sparse-4", Fail("x".into())),
            vec!["|\n\nParent moves: abc123 on lineage-sub-zone; level k 3-request asked after it.\n"],
            "INCOMPLETE: not run in this run: ting-plain-8, ting-plain-9",
        ),
        (
            "compare cells",
            "plain",
            &compared[..],
            compares.into(),
            vec![
                "| 1 | lineage-develop | - | 1 (shape 1) | - | PASS 2 |",
                "| 2 | lineage-zone | lineage-develop | 2 (shape 2) | not recorded | FAIL 1 of 2 |",
                "| 3 | lineage-sub-zone | lineage-zone | 3 (shape 3) | not recorded | not run |",
                "| 4 | lineage-request | lineage-sub-zone | 4 (shape 4) | not recorded | PASS 1 |",
            ],
            "FAIL",
        ),
        (
            "sparse, the plain runs left out",
            "sparse",
            &all[..],
            with("sparse-4", Fail("x".into())),
            vec![
                "# Lineage depth record: Git sparse (cone)",
                "`git config branch.<branch>.ccvcslibParent`",
                "`git config ccvcslib.trunk`",
                "## ting-sparse-4\n",
                "| level | query | callers-root | callers-callee | explore | node | callees | impact | files | status |",
                "Sparse layout (how each level was made):",
                "Run verdict: FAIL",
            ],
            "FAIL",
        ),
        (
            "given passes with no missing shapes",
            "given",
            &given[..],
            with("given-4", Pass),
            vec![
                "# Lineage depth record: Wuji given folders\n",
                "## ting-given-4\n",
                "| 4 | no answer | no answer | no answer | no answer | no answer | no answer | no answer | no answer | no answer |\n\
                 | 4 cases | no answer | no answer | no answer | no answer | no answer | no answer | no answer | no answer | no answer |\n",
                "| level | git config | sparse-checkout patterns | inheritance |\n|---|---|---|---|\n",
                "Run verdict: PASS",
            ],
            "PASS",
        ),
        ("a given run fails", "given", &given[..], with("given-4", Fail("x".into())), vec!["Run verdict: FAIL"], "FAIL"),
        (
            "a given run not ready",
            "given",
            &given[..],
            with("given-4", NotRun("NOT READY: level_2 after 900 seconds".into())),
            vec!["Run verdict: NOT READY"],
            "NOT READY",
        ),
        ("a given run not run", "given", &given[..], with("given-4", NotRun("x".into())), vec!["Run verdict: NOT RUN"], "NOT RUN"),
        ("no given run", "given", &all[..], with("plain-4", Pass), vec!["Wuji given folders"], "INCOMPLETE: no given run"),
    ] {
        let report = render_lineage_report(layout, runs, &verdicts);
        for token in tokens {
            assert!(report.contains(token), "{case}: no {token:?} in\n{report}");
        }
        let other = if layout == "plain" { "ting-sparse-4" } else { "ting-plain" };
        assert!(!report.contains(other), "{case}: {other} in\n{report}");
        assert_eq!(report.contains("Levels 1 to k-1"), layout != "given", "{case}: {report}");
        assert!(report.ends_with(&format!("## Verdict\n\n{want}\n")), "{case}: want {want} in\n{report}");
    }
    let unmoved = render_lineage_report("plain", &all, &with("plain-4", Pass));
    assert!(!unmoved.contains("Parent moves:"), "{unmoved}");
    assert!(!unmoved.contains("Sparse layout (how each level was made):"), "{unmoved}");
    assert!(unmoved.contains("| level | query | callers-root | callers-callee | explore | node | callees | impact | files | status |"), "{unmoved}");
}
