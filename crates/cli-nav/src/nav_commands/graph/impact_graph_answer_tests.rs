// codechi:test zut
//! The impact tool's JSON object read back as the answer the fork's impact text prints.

use super::impact_graph_answer;
use serde_json::json;

fn entry(id: &str, path: &str, line: u32, uncertain: bool) -> serde_json::Value {
    json!({"id": id, "name": id, "kind": "function", "filePath": path, "startLine": line, "uncertainPath": uncertain})
}

#[test]
fn zut_impact_graph_answer() {
    let found = json!({
        "symbol": "t", "depth": 3, "targets": [], "ambiguous": true, "aggregation": "union", "file": "x.ts",
        "filteredOut": true, "note": "the note",
        "definitions": [
            {
                "definition": {"name": "t", "kind": "method", "filePath": "t.ts", "startLine": 4, "id": "t1",
                    "qualifiedName": "T.t", "language": "java"},
                "roots": ["t1"], "nodeCount": 3, "edgeCount": 2,
                "affected": [entry("t1", "t.ts", 4, false), entry("a", "a.ts", 2, false), entry("b", "b.ts", 9, true)],
            },
            {
                "definition": {"name": "t", "kind": "function", "filePath": "u.ts", "startLine": 1, "id": "t2",
                    "qualifiedName": "", "language": "typescript"},
                "roots": ["t2"], "nodeCount": 1, "edgeCount": 0, "affected": [entry("t2", "u.ts", 1, false)],
            },
        ],
    });
    let answer = impact_graph_answer(&found, "t", Some("x.ts"));
    assert_eq!((answer.command, answer.symbol, answer.file), ("impact", "t", Some("x.ts")));
    assert_eq!((answer.number, answer.filtered_out, answer.note.as_deref()), (3.0, true, Some("the note")));
    assert_eq!(answer.collected.len(), 2);
    // (definition, its id, kind, qualified name, language, line; affected ids; uncertain ids)
    let rows = [
        ("first", "t1", "method", "T.t", "java", 4, vec!["t1", "a", "b"], vec!["b"]),
        ("second", "t2", "function", "", "typescript", 1, vec!["t2"], vec![]),
    ];
    for (entry, (case, id, kind, qualified, language, line, affected, uncertain)) in answer.collected.iter().zip(rows) {
        let head = &entry.group[0];
        assert_eq!(entry.group.len(), 1, "{case}");
        assert_eq!(
            (head.id.as_str(), head.kind.as_str(), head.qualified_name.as_str(), head.language.as_str(), head.start_line),
            (id, kind, qualified, language, line),
            "{case}"
        );
        assert_eq!(entry.nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), affected, "{case}");
        let mut marked: Vec<&str> = entry.uncertain.iter().map(String::as_str).collect();
        marked.sort();
        assert_eq!(marked, uncertain, "{case}");
    }
    assert_eq!((answer.collected[0].nodes[2].file_path.as_str(), answer.collected[0].nodes[2].start_line), ("b.ts", 9));
    assert!(answer.union.nodes.is_empty());
    let plain = impact_graph_answer(&json!({"filteredOut": false, "definitions": []}), "t", None);
    assert_eq!((plain.number.is_nan(), plain.filtered_out, plain.note, plain.collected.len()), (true, false, None, 0));
}
