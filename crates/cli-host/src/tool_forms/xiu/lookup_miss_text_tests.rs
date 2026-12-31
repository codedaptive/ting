// codechi:test rit
use super::lookup_miss_text::lookup_miss_text;
use serde_json::json;

#[test]
fn zut_lookup_miss_text() {
    let rows = [
        (json!({"id": "a.ts::x", "name": "x", "file": "a.ts"}), None),
        (
            json!({"candidates": [], "not_found": "No symbol named \"zz\" in the index."}),
            Some(("No symbol named \"zz\" in the index.\n", vec![])),
        ),
        (
            json!({"candidates": [
                {"id": "a.ts::x", "kind": "function", "file": "a.ts", "start_line": 2, "end_line": 4, "stale": true},
                {"id": "b.ts::x", "kind": "variable", "file": "b.ts"},
                {"id": "c.ts::x", "kind": "class", "file": "c.ts", "start_line": 7, "stale": true}
            ]}),
            Some((
                "Several symbols match; ask again with an id:\n  a.ts::x  function  a.ts:2-4\n  b.ts::x  variable\n  c.ts::x  class\n",
                vec!["a.ts", "c.ts"],
            )),
        ),
    ];
    for (answer, want) in rows {
        let want =
            want.map(|(text, stale)| (text.to_string(), stale.into_iter().map(String::from).collect::<Vec<_>>()));
        assert_eq!(lookup_miss_text(&answer), want, "{answer}");
    }
}
