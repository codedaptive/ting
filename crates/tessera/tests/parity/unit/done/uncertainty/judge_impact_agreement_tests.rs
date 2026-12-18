// codechi:test zut
use std::collections::HashSet;

use serde_json::{json, Value};

use crate::done::RuleOutcome;
use crate::done::uncertainty::{judge_impact_agreement, SuspectEdges};

#[test]
fn zut_judge_impact_agreement() {
    let suspects = SuspectEdges {
        ids: HashSet::from([("b".to_string(), "r".to_string())]),
        names: HashSet::new(),
    };
    let edge = |kind: &str, source: &str, by: &str, confidence: Option<f64>, marks: Option<(f64, bool)>| {
        let mut edge = json!({"source": source, "target": "r", "kind": kind, "metadata": {"resolvedBy": by}});
        if let Some(c) = confidence {
            edge["metadata"]["confidence"] = json!(c);
        }
        if let Some((c, name_only)) = marks {
            edge["confidence"] = json!(c);
            edge["nameOnly"] = json!(name_only);
        }
        edge
    };
    let fuzzy_type_ref = |source: &str, marks| {
        let mut e = edge("references", source, "fuzzy", None, marks);
        e["metadata"]["typeQualified"] = json!(true);
        e
    };
    let answer = |edges: Vec<Value>| format!("{:#}\n--- exit 0 ---\n", json!({"definitions": [{"edges": edges}]}));
    let mut failed = Vec::new();
    for (case, edges, with_suspects, want) in [
        (
            "agreeing marks",
            vec![
                edge("calls", "b", "exact-match", Some(0.7), Some((0.7, true))),
                edge("calls", "c", "import", Some(0.9), None),
                edge("calls", "d", "import", None, None),
                edge("calls", "e", "instance-method", Some(0.65), Some((0.65, false))),
            ],
            true,
            None,
        ),
        ("a listed edge unmarked", vec![edge("calls", "b", "exact-match", Some(0.9), None)], true, Some("suspects lists it")),
        ("the same, suspects not read", vec![edge("calls", "b", "exact-match", Some(0.9), None)], false, None),
        ("fuzzy, not name-only", vec![edge("calls", "f", "fuzzy", Some(0.9), Some((0.9, false)))], true, Some("bound `fuzzy`")),
        ("below 0.8, unmarked", vec![edge("calls", "g", "import", Some(0.4), None)], true, Some("0.4 is below 0.8")),
        ("a mark's confidence differs", vec![edge("calls", "h", "fuzzy", Some(0.5), Some((0.9, true)))], true, Some("not its recorded 0.5")),
        ("marked with no cause", vec![edge("calls", "i", "import", Some(0.9), Some((0.9, false)))], true, Some("neither name-only")),
        (
            "name-only edges suspects does not list",
            vec![edge("calls", "j", "fuzzy", Some(0.5), Some((0.5, true))), edge("calls", "k", "fuzzy", None, Some((1.0, true)))],
            true,
            Some("edge j → r (calls): `nameOnly`, but suspects does not list it (and 1 more edges)"),
        ),
        ("name-only, suspects not read", vec![edge("calls", "j", "fuzzy", Some(0.5), Some((0.5, true)))], false, None),
        ("listed reference marked", vec![edge("references", "b", "exact-match", Some(0.9), Some((0.9, true)))], true, None),
        ("listed reference unmarked", vec![edge("references", "b", "exact-match", Some(0.9), None)], true, Some("suspects lists it")),
        ("unlisted reference marked", vec![edge("references", "c", "fuzzy", None, Some((1.0, true)))], true, None),
        ("unlisted reference without confidence", vec![edge("references", "c", "fuzzy", None, None)], true, Some("bound `fuzzy`")),
        ("unlisted fuzzy import marked", vec![edge("imports", "c", "fuzzy", None, Some((1.0, true)))], true, None),
        ("contains marked name-only", vec![edge("contains", "c", "fuzzy", None, Some((1.0, true)))], true, Some("`nameOnly` on a")),
        ("fuzzy exports unmarked", vec![edge("exports", "c", "fuzzy", None, None)], true, None),
        ("fuzzy type-qualified reference, unmarked", vec![fuzzy_type_ref("c", None)], true, Some("bound `fuzzy`")),
        ("listed fuzzy type-qualified reference marked name-only", vec![fuzzy_type_ref("b", Some((1.0, true)))], true, None),
    ] {
        if std::panic::catch_unwind(|| {
            let verdict = judge_impact_agreement("impact/q-json", &answer(edges), with_suspects.then_some(&suspects));
            assert_eq!((verdict.rule, verdict.answer.as_str(), verdict.line), (50, "impact/q-json", None), "{case}");
            assert_eq!(verdict.owner, "tools crates/tool-support/src/queries_shared/mark_edge.rs:17");
            match want {
                None => assert_eq!(verdict.outcome, RuleOutcome::Pass, "{case}"),
                Some(part) => assert!(matches!(&verdict.outcome, RuleOutcome::Fail(f) if f.contains(part)), "{case}: {verdict:?}"),
            }
        }).is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
