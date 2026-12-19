// codechi:test zut
use std::collections::HashSet;

use serde_json::{json, Value};

use crate::done::RuleOutcome;
use crate::done::uncertainty::{judge_impact_agreement, SuspectEdges};

#[test]
fn zut_judge_impact_agreement() {
    let suspects = SuspectEdges {
        ids: HashSet::from([("b".to_string(), "r".to_string()), ("xb".to_string(), "r".to_string()), ("e".to_string(), "r".to_string())]),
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
    let qualified_reference = |source: &str, by: &str, confidence: Option<f64>, marks: Option<(f64, bool)>| {
        let mut reference = edge("references", source, by, confidence, marks);
        reference["target"] = json!("T");
        reference["metadata"]["typeQualified"] = json!(true);
        reference
    };
    let answer = |edges: Vec<Value>| {
        let affected: Vec<Value> = edges.iter().map(|edge| {
            let source = edge["source"].as_str().unwrap();
            json!({"id": source, "filePath": if source.starts_with('x') { "x.rs" } else { "r.rs" }})
        }).collect();
        format!("{:#}\n--- exit 0 ---\n", json!({"definitions": [{
            "definition": {"id": "r", "filePath": "r.rs"},
            "affected": affected,
            "edges": edges
        }]}))
    };
    for (case, edges, with_suspects, want) in [
        (
            "agreeing marks",
            vec![
                edge("calls", "xb", "exact-match", Some(0.7), Some((0.7, true))),
                edge("calls", "c", "import", Some(0.9), None),
                edge("calls", "d", "import", None, None),
                edge("calls", "e", "instance-method", Some(0.65), Some((0.65, true))),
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
        ("listed reference marked", vec![edge("references", "xb", "exact-match", Some(0.9), Some((0.9, true)))], true, None),
        ("same-file exact-match call marked", vec![edge("calls", "b", "exact-match", Some(0.9), Some((0.9, true)))], true, Some("rule 50 does not name")),
        ("qualified reference marked, suspects read", vec![qualified_reference("c", "fuzzy", Some(0.7), Some((0.7, true)))], true, None),
        ("qualified reference marked, suspects not read", vec![qualified_reference("c", "fuzzy", Some(0.7), Some((0.7, true)))], false, None),
        ("qualified fuzzy reference unmarked", vec![qualified_reference("c", "fuzzy", Some(0.7), None)], true, Some("bound `fuzzy`")),
        ("qualified reference of a listed caller, unmarked, import", vec![qualified_reference("b", "import", None, None)], true, None),
        ("listed plain reference unmarked passes: suspects lists calls only", vec![edge("references", "b", "exact-match", Some(0.9), None)], true, None),
        ("qualified reference whose pair suspects lists, unmarked, passes", vec![{
            let mut reference = edge("references", "b", "import", None, None);
            reference["metadata"]["typeQualified"] = json!(true);
            reference
        }], true, None),
        ("unlisted reference marked", vec![edge("references", "c", "fuzzy", None, Some((1.0, true)))], true, None),
        ("unlisted reference without confidence", vec![edge("references", "c", "fuzzy", None, None)], true, Some("bound `fuzzy`")),
        ("unlisted fuzzy import marked", vec![edge("imports", "c", "fuzzy", None, Some((1.0, true)))], true, None),
        ("contains marked name-only", vec![edge("contains", "c", "fuzzy", None, Some((1.0, true)))], true, Some("`nameOnly` on a")),
        ("fuzzy exports unmarked", vec![edge("exports", "c", "fuzzy", None, None)], true, None),
        ("same-file exact-match import unmarked", vec![edge("imports", "c", "exact-match", None, None)], true, Some("bound `exact-match`")),
        ("same-file exact-match import marked", vec![edge("imports", "c", "exact-match", None, Some((1.0, true)))], true, None),
        ("cross-file exact-match reference unmarked", vec![edge("references", "x1", "exact-match", None, None)], true, Some("bound `exact-match`")),
        ("cross-file function-ref reference unmarked", vec![edge("references", "x2", "function-ref", None, None)], true, Some("bound `function-ref`")),
        ("same-file function-ref reference unmarked", vec![edge("references", "c", "function-ref", None, None)], true, None),
        ("instance-method at 0.5 unmarked", vec![edge("calls", "c", "instance-method", Some(0.5), None)], true, Some("bound `instance-method`")),
        ("instance-method at 0.85 unmarked", vec![edge("calls", "c", "instance-method", Some(0.85), None)], true, Some("bound `instance-method`")),
        ("instance-method at 0.95 unmarked", vec![edge("calls", "c", "instance-method", Some(0.95), None)], true, None),
        ("listed contains unmarked", vec![edge("contains", "b", "import", None, None)], true, None),
    ] {
        let verdict = judge_impact_agreement("impact/q-json", &answer(edges), with_suspects.then_some(&suspects));
        assert_eq!((verdict.rule, verdict.answer.as_str(), verdict.line), (50, "impact/q-json", None), "{case}");
        assert_eq!(verdict.owner, "tools crates/tool-support/src/queries_shared/mark_edge.rs:17", "{case}");
        match want {
            None => assert_eq!(verdict.outcome, RuleOutcome::Pass, "{case}"),
            Some(part) => assert!(matches!(&verdict.outcome, RuleOutcome::Fail(f) if f.contains(part)), "{case}: {verdict:?}"),
        }
    }
}
