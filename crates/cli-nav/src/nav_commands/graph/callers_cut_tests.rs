// codechi:test rit
//! The callers a `callers` answer shows and the limit it is cut at, text and JSON (SPEC-ting-server rules 45
//! and 46).

use super::callers_cut;
use super::print_graph_text_tests::{entry, node};
use super::{CollectedDefinition, GraphAnswer};
use ::shared::Node;

fn answer(collected: Vec<CollectedDefinition>, union: Vec<Node>, number: f64) -> GraphAnswer<'static> {
    GraphAnswer {
        command: "callers", symbol: "t", file: None, filtered_out: false, note: None,
        collected, union: entry(vec![], union, vec![]), number,
    }
}

#[test]
fn zut_callers_cut() {
    let t = |path: &str| node("t", "function", path, 1);
    let caller = |id: &str| node(id, "function", "c.ts", 2);
    // Each row: case, definitions as (definition, its callers), the union, the limit, then for text and for JSON
    // the shown callers' ids and the cut.
    type Expected = (&'static [&'static str], Option<f64>);
    let rows: [(&str, Vec<(Node, Vec<Node>)>, Vec<Node>, f64, Expected, Expected); 3] = [
        (
            "two definitions with one distinct caller each, limit 1",
            vec![(t("t.ts"), vec![caller("a")]), (t("u.ts"), vec![caller("b")])],
            vec![caller("a"), caller("b")],
            1.0,
            (&["a", "b"], None),
            (&["a", "b"], Some(1.0)),
        ),
        (
            "one definition with two callers, limit 1",
            vec![(t("t.ts"), vec![caller("a"), caller("b")])],
            vec![caller("a"), caller("b")],
            1.0,
            (&["a"], Some(1.0)),
            (&["a"], Some(1.0)),
        ),
        (
            "under the limit everywhere",
            vec![(t("t.ts"), vec![caller("a")]), (t("u.ts"), vec![caller("b")])],
            vec![caller("a"), caller("b")],
            5.0,
            (&["a", "b"], None),
            (&["a", "b"], None),
        ),
    ];
    for (case, definitions, union, number, text, json) in rows {
        let collected = definitions.into_iter().map(|(t, callers)| entry(vec![t], callers, vec![])).collect();
        let answer = answer(collected, union, number);
        for (form, is_json, (ids, cut)) in [("text", false, text), ("json", true, json)] {
            let (shown, got_cut) = callers_cut(&answer, is_json);
            let shown: Vec<&str> = shown.iter().map(|node| node.id.as_str()).collect();
            assert_eq!((shown.as_slice(), got_cut), (ids, cut), "{case}, {form}");
        }
    }
}
