use std::collections::HashSet;

use serde_json::{json, Value};

use crate::done::RuleOutcome;
use crate::done::uncertainty::{judge_impact_agreement, SuspectEdges};

/// Rule 50: name-only is suspects' test (`fuzzy`; `exact-match` from another file; ...), low confidence is below
/// 0.8, and an edge with no confidence recorded counts as 1; a name-only edge is one suspects lists, an edge marked
/// only for its confidence need not be. Suspects lists b → r.
fn zut_judge_impact_agreement() {
    let suspects = SuspectEdges {
        ids: HashSet::from([("b".to_string(), "r".to_string())]),
        names: HashSet::new(),
    };
    let edge = |source: &str, by: &str, confidence: Option<f64>, marks: Option<(f64, bool)>| {
        let mut edge = json!({"source": source, "target": "r", "kind": "calls", "metadata": {"resolvedBy": by}});
        if let Some(c) = confidence {
            edge["metadata"]["confidence"] = json!(c);
        }
        if let Some((c, name_only)) = marks {
            edge["confidence"] = json!(c);
            edge["nameOnly"] = json!(name_only);
        }
        edge
    };
    let answer = |edges: Vec<Value>| format!("{:#}\n--- exit 0 ---\n", json!({"definitions": [{"edges": edges}]}));
    for (case, edges, with_suspects, want) in [
        (
            "agreeing marks",
            vec![
                edge("b", "exact-match", Some(0.7), Some((0.7, true))),
                edge("c", "import", Some(0.9), None),
                edge("d", "import", None, None),
                edge("e", "instance-method", Some(0.65), Some((0.65, false))),
            ],
            true,
            None,
        ),
        ("a listed edge unmarked", vec![edge("b", "exact-match", Some(0.9), None)], true, Some("suspects lists it")),
        ("the same, suspects not read", vec![edge("b", "exact-match", Some(0.9), None)], false, None),
        ("fuzzy, not name-only", vec![edge("f", "fuzzy", Some(0.9), Some((0.9, false)))], true, Some("bound `fuzzy`")),
        ("below 0.8, unmarked", vec![edge("g", "import", Some(0.4), None)], true, Some("0.4 is below 0.8")),
        ("a mark's confidence differs", vec![edge("h", "fuzzy", Some(0.5), Some((0.9, true)))], true, Some("not its recorded 0.5")),
        ("marked with no cause", vec![edge("i", "import", Some(0.9), Some((0.9, false)))], true, Some("neither name-only")),
        (
            "name-only edges suspects does not list",
            vec![edge("j", "fuzzy", Some(0.5), Some((0.5, true))), edge("k", "fuzzy", None, Some((1.0, true)))],
            true,
            Some("edge j → r (calls): `nameOnly`, but suspects does not list it (and 1 more edges)"),
        ),
        ("name-only, suspects not read", vec![edge("j", "fuzzy", Some(0.5), Some((0.5, true)))], false, None),
    ] {
        let verdict = judge_impact_agreement("impact/q-json", &answer(edges), with_suspects.then_some(&suspects));
        assert_eq!((verdict.rule, verdict.answer.as_str(), verdict.line), (50, "impact/q-json", None), "{case}");
        assert_eq!(verdict.owner, "tools crates/tool-support/src/queries_shared/mark_edge.rs:17");
        match want {
            None => assert_eq!(verdict.outcome, RuleOutcome::Pass, "{case}"),
            Some(part) => assert!(matches!(&verdict.outcome, RuleOutcome::Fail(f) if f.contains(part)), "{case}: {verdict:?}"),
        }
    }
}

case_table! {
    zut_judge_impact_agreement,
}
