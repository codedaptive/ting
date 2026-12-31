// codechi:test rit
//! `GraphAnswer` as the answers read it: `command` picks the result key, the title and what `number` means (the
//! limit for callers/callees, the depth for impact); `symbol` is echoed; `file` and `note` appear only when set;
//! more than one `collected` definition is an ambiguous union; `union` is the top-level list.

use super::{graph_json, print_graph_text, CollectedDefinition, GraphAnswer};
use ::cli_support::UNICODE_GLYPHS as G;
use ::shared::Node;
use serde_json::{json, Value};

fn node(id: &str, path: &str) -> Node {
    serde_json::from_value(json!({
        "id": id, "kind": "function", "name": id, "qualifiedName": "", "filePath": path,
        "language": "go", "startLine": 1, "endLine": 1, "startColumn": 0, "endColumn": 0, "updatedAt": 0,
    }))
    .unwrap()
}

fn definition(id: &str, path: &str, results: &[&str]) -> CollectedDefinition {
    CollectedDefinition { group: vec![node(id, path)], nodes: results.iter().map(|r| node(r, "r.go")).collect(), edges: Vec::new(), ..CollectedDefinition::default() }
}

fn answer<'a>(command: &'a str, collected: Vec<CollectedDefinition>, union: &[&str], number: f64) -> GraphAnswer<'a> {
    GraphAnswer {
        command, symbol: "Run", file: None, filtered_out: false, note: None, collected,
        union: definition("", "", union), number,
    }
}

fn text(answer: &GraphAnswer<'_>) -> String {
    let mut out = Vec::new();
    print_graph_text(answer, &G, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn the_command_picks_the_result_key_and_what_the_number_means() {
    let callees = graph_json(&answer("callees", vec![definition("t", "t.go", &["a"])], &["a"], 3.0));
    assert!(callees.get("callees").is_some() && callees.get("callers").is_none() && callees.get("depth").is_none());
    // By value: the spelling of the printed number is print_graph_json's, pinned by its own tests.
    assert_eq!(callees["limit"].as_f64(), Some(3.0));
    assert!(text(&answer("callers", vec![definition("t", "t.go", &[])], &[], 20.0)).starts_with("\nCallers of \"Run\" (0):\n"));
}

#[test]
fn file_filtered_out_and_note_appear_as_given() {
    let mut given = answer("callers", vec![definition("t", "t.go", &[])], &[], 20.0);
    given.file = Some("x.go");
    given.filtered_out = true;
    given.note = Some("the note".into());
    let out = graph_json(&given);
    assert_eq!((&out["symbol"], &out["file"], &out["filteredOut"], &out["note"]), (&json!("Run"), &json!("x.go"), &json!(true), &json!("the note")));
    assert!(text(&given).starts_with(&format!("{} the note\n", G.warn)));
    let plain = graph_json(&answer("callers", vec![definition("t", "t.go", &[])], &[], 20.0));
    assert!(plain.get("file").is_none() && plain.get("note").is_none());
    assert_eq!(plain["filteredOut"], false);
}

#[test]
fn several_collected_definitions_are_an_ambiguous_union_read_from_union() {
    let two = answer("callers", vec![definition("t", "t.go", &["a"]), definition("t", "u.go", &["b"])], &["a", "b"], 20.0);
    let out = graph_json(&two);
    assert_eq!((&out["ambiguous"], &out["aggregation"]), (&json!(true), &json!("union")));
    let top: Vec<&str> = out["callers"].as_array().unwrap().iter().map(|n| n["name"].as_str().unwrap()).collect();
    assert_eq!((top, &out["total"]), (vec!["a", "b"], &json!(2)));
    assert!(text(&two).starts_with("\nCallers of \"Run\" — 2 distinct definitions (narrow with --file):\n"));
    let one = graph_json(&answer("callers", vec![definition("t", "t.go", &["a"])], &["a"], 20.0));
    assert_eq!((&one["ambiguous"], &one["aggregation"]), (&json!(false), &Value::from("definition")));
}
