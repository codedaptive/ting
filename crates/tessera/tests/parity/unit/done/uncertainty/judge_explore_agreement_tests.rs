// codechi:test zut
use std::collections::HashSet;

use crate::done::RuleOutcome;
use crate::done::uncertainty::{judge_explore_agreement, SuspectEdges};

#[test]
fn zut_judge_explore_agreement() {
    let names = [("reenroll", "save"), ("push", "reenroll"), ("push", "Store")];
    let suspects = SuspectEdges {
        ids: HashSet::new(),
        names: names.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(),
    };
    let answer = |calls: &str, references: &str| {
        format!("**Relationships**\n\n**calls:**\n{calls}\n**references:**\n{references}\n**Source Code**\n--- exit 0 ---\n")
    };
    let mut failed = Vec::new();
    for (case, text, want) in [
        (
            "listed edges marked",
            answer("- reenroll → save [name only] [low confidence 0.65]\n- push → reenroll [name only]\n- a → b", "- a → T"),
            None,
        ),
        ("a listed edge unmarked", answer("- a → b\n- reenroll → save", "- a → T"), Some((5, "reenroll → save"))),
        ("one marked line of a listed pair is enough", answer("- push → reenroll\n- push → reenroll [name only]", ""), None),
        ("low confidence at 0.8", answer("- a → b [low confidence 0.8]", ""), Some((4, "not below 0.8"))),
        ("low confidence only, not listed", answer("- a → b [low confidence 0.4]", ""), None),
        (
            "name only on an edge suspects does not list",
            answer("- a → b\n- a → c [name only]\n- c → d [name only] [low confidence 0.3]", ""),
            Some((5, "a → c, which suspects does not list (and 1 more)")),
        ),
        (
            "a flow arrow marked name only, not listed",
            "**Flow (call path among the symbols you queried)**\n1. run (a.swift:1)\n   ↓ calls [name only]\n2. save (b.swift:2)\n"
                .to_string(),
            Some((3, "run → save, which suspects does not list")),
        ),
        ("listed reference marked", answer("", "- push → Store [name only]"), None),
        ("listed reference unmarked", answer("", "- push → Store"), Some((6, "suspects lists push → Store, shown with no mark"))),
        ("unlisted reference marked", answer("", "- a → T [name only]"), None),
        ("unlisted import marked", answer("", "**imports:**\n- a → T [name only]"), None),
        ("name only on exports", answer("", "**exports:**\n- a → T [name only]"), Some((7, "exports edge"))),
        ("name only on another kind", answer("", "**contains:**\n- push → Store [name only]"), Some((7, "contains edge"))),
        ("reference mark covers the call pair", answer("- push → Store", "- push → Store [name only]"), None),
        (
            "a flow arrow of a listed edge, unmarked",
            "**Flow (call path among the symbols you queried)**\n1. reenroll (a.swift:1)\n   ↓ calls\n2. save (b.swift:2)\n"
                .to_string(),
            Some((3, "reenroll → save")),
        ),
    ] {
        if std::panic::catch_unwind(|| {
            let verdict = judge_explore_agreement("explore/q", &text, &suspects);
            assert_eq!((verdict.rule, verdict.answer.as_str()), (50, "explore/q"), "{case}");
            assert_eq!(verdict.owner, "tools crates/tool-support/src/queries_shared/mark_edge.rs:17");
            match want {
                None => assert_eq!(verdict.outcome, RuleOutcome::Pass, "{case}"),
                Some((line, part)) => {
                    assert_eq!(verdict.line, Some(line), "{case}");
                    assert!(matches!(&verdict.outcome, RuleOutcome::Fail(f) if f.contains(part)), "{case}: {verdict:?}");
                }
            }
        }).is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
