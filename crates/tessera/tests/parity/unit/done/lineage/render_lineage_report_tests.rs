// codechi:test zut
use crate::done::lineage::{render_lineage_report, LineageRun};
use crate::done::RuleOutcome::{self, Fail, NotRun, Pass};
use crate::done::RuleVerdict;

const FOUR: [&str; 4] = ["develop", "zone", "sub-zone", "request"];
const EIGHT: [&str; 8] = ["develop", "l1", "l2", "l3", "l4", "l5", "l6", "request"];
const NINE: [&str; 9] = ["develop", "l1", "l2", "l3", "l4", "l5", "l6", "l7", "request"];

fn run(shape: &str, names: &[&str]) -> LineageRun {
    let (layout, _) = shape.split_once('-').unwrap();
    let mut facts: Vec<(String, String)> = [
        ("layout", layout.to_owned()),
        ("shape", shape.to_owned()),
        ("corpus", "ting".to_owned()),
        ("run_id", format!("R-{shape}")),
        ("attach", "vcs-parent".to_owned()),
        ("shape_levels", names.len().to_string()),
        ("branches", names.iter().map(|name| format!("lineage-{name} ")).collect::<String>()),
        ("depth_read", if names.len() > 8 { "refused" } else { "index-state" }.to_owned()),
    ]
    .map(|(key, value)| (key.to_owned(), value))
    .into();
    facts.extend((2..=names.len()).map(|n| (format!("parent_level_{n}"), format!("lineage-{}", names[n - 2]))));
    facts.extend((1..=names.len().min(8)).map(|n| (format!("depth_level_{n}"), n.to_string())));
    LineageRun { name: format!("ting-{shape}"), facts, steps: vec![], guidance: vec![], ninth: vec![] }
}

fn verdict(shape: &str, outcome: RuleOutcome) -> RuleVerdict {
    RuleVerdict { rule: 81, answer: format!("ting-{shape}/depth/level-1"), line: None, outcome, owner: "o".into() }
}

#[test]
fn zut_render_lineage_report() {
    let mut all = [run("plain-4", &FOUR), run("plain-8", &EIGHT), run("plain-9", &NINE), run("sparse-4", &FOUR)];
    all[1].facts.retain(|(key, _)| key != "parent_level_5");
    all[1].facts.iter_mut().find(|(key, _)| key == "depth_level_8").unwrap().1 = "7".into();
    let no_eight = [run("plain-4", &FOUR), run("plain-9", &NINE)];
    let with = |shape: &str, outcome: RuleOutcome| {
        let mut verdicts: Vec<RuleVerdict> = ["plain-4", "plain-8", "plain-9"].map(|s| verdict(s, Pass)).into();
        verdicts.push(verdict(shape, outcome));
        verdicts
    };
    let not_ready = NotRun("NOT READY: sparse-not-ready (sync's open defect) at level_3 after 900 seconds; not rerun".into());
    for (case, layout, runs, verdicts, tokens, want) in [
        (
            "plain passes, the sparse run left out",
            "plain",
            &all[..],
            with("sparse-4", Fail("x".into())),
            vec![
                "# Lineage depth record: plain Git",
                "## ting-plain-4\n",
                "run R-plain-4 · corpus ting · shape plain-4 · attach vcs-parent",
                "| 1 | lineage-develop | - | 1 (shape 1) |",
                "| 4 | lineage-request | lineage-sub-zone | 4 (shape 4) |",
                "| 5 | lineage-l4 | not read | 5 (shape 5) |",
                "| 8 | lineage-request | lineage-l6 | 7 (shape 8) |",
                "| 9 | lineage-request | lineage-l7 | refused |",
                "rule 81 ting-plain-9/depth/level-1: PASS",
                "Run verdict: PASS",
            ],
            "PASS",
        ),
        ("a plain run fails", "plain", &all[..], with("plain-8", Fail("x".into())), vec!["Run verdict: FAIL"], "FAIL"),
        ("a plain run not ready", "plain", &all[..], with("plain-9", not_ready), vec!["Run verdict: NOT READY"], "NOT READY"),
        ("no plain-8 run", "plain", &no_eight[..], with("plain-4", Pass), vec!["## ting-plain-9\n"], "INCOMPLETE: no run of plain-8"),
        (
            "sparse, the plain runs left out",
            "sparse",
            &all[..],
            with("sparse-4", Fail("x".into())),
            vec!["# Lineage depth record: sparse Wuji", "## ting-sparse-4\n", "Run verdict: FAIL"],
            "FAIL",
        ),
    ] {
        let report = render_lineage_report(layout, runs, &verdicts);
        for token in tokens {
            assert!(report.contains(token), "{case}: no {token:?} in\n{report}");
        }
        let other = if layout == "plain" { "ting-sparse-4" } else { "ting-plain" };
        assert!(!report.contains(other), "{case}: {other} in\n{report}");
        assert!(report.ends_with(&format!("## Verdict\n\n{want}\n")), "{case}: want {want} in\n{report}");
    }
}
