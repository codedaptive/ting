// codechi:test rit
use serde_json::json;
use shared::{Node, NodeKind};

use super::indexed_project_segment_matches::verify_segment_names;
use super::SegmentMatch;

fn node(name: &str, kind: &str, path: &str, line: u32) -> Node {
    serde_json::from_value(json!({
        "id": name, "kind": kind, "name": name, "qualifiedName": name,
        "filePath": path, "language": "rust", "startLine": line, "endLine": line,
        "startColumn": 0, "endColumn": 0, "updatedAt": 0
    }))
    .unwrap()
}

fn names(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).into()).collect()
}

#[test]
fn zut_cap_keeps_proposed_order_and_stops_lookups() {
    let mut calls = Vec::new();
    let matches = verify_segment_names(names(&["B", "A", "C"]), 2, |name| {
        calls.push(name.to_string());
        Ok(match name {
            "B" => vec![node("B", "function", "b.rs", 2)],
            "A" => vec![node("A", "class", "a.rs", 3)],
            _ => panic!("lookup after cap: {name}"),
        })
    })
    .unwrap();

    assert_eq!(calls, ["B", "A"]);
    assert_eq!(matches, vec![
        SegmentMatch { name: "B".into(), kind: NodeKind::Function, file_path: "b.rs".into(), start_line: 2 },
        SegmentMatch { name: "A".into(), kind: NodeKind::Class, file_path: "a.rs".into(), start_line: 3 },
    ]);
}

#[test]
fn zut_zero_limit_does_not_look_up_any_name() {
    let mut calls = Vec::new();
    let matches = verify_segment_names(names(&["A"]), 0, |name| {
        calls.push(name.to_string());
        Ok(vec![node("A", "function", "a.rs", 1)])
    })
    .unwrap();

    assert_eq!(calls, Vec::<String>::new());
    assert_eq!(matches, Vec::<SegmentMatch>::new());
}

#[test]
fn zut_missing_name_does_not_count_toward_cap() {
    let mut calls = Vec::new();
    let matches = verify_segment_names(names(&["gone", "A", "B", "C"]), 2, |name| {
        calls.push(name.to_string());
        Ok(match name {
            "gone" => vec![],
            "A" => vec![node("A", "function", "a.rs", 4)],
            "B" => vec![node("B", "class", "b.rs", 5)],
            _ => panic!("lookup after cap: {name}"),
        })
    })
    .unwrap();

    assert_eq!(calls, ["gone", "A", "B"]);
    assert_eq!(matches, vec![
        SegmentMatch { name: "A".into(), kind: NodeKind::Function, file_path: "a.rs".into(), start_line: 4 },
        SegmentMatch { name: "B".into(), kind: NodeKind::Class, file_path: "b.rs".into(), start_line: 5 },
    ]);
}

#[test]
fn zut_file_and_import_only_names_do_not_count_toward_cap() {
    let mut calls = Vec::new();
    let matches = verify_segment_names(names(&["files", "imports", "A", "B", "C"]), 2, |name| {
        calls.push(name.to_string());
        Ok(match name {
            "files" => vec![node("files", "file", "file.rs", 1)],
            "imports" => vec![node("imports", "import", "import.rs", 2)],
            "A" => vec![node("A", "function", "a.rs", 4)],
            "B" => vec![node("B", "class", "b.rs", 5)],
            _ => panic!("lookup after cap: {name}"),
        })
    })
    .unwrap();

    assert_eq!(calls, ["files", "imports", "A", "B"]);
    assert_eq!(matches, vec![
        SegmentMatch { name: "A".into(), kind: NodeKind::Function, file_path: "a.rs".into(), start_line: 4 },
        SegmentMatch { name: "B".into(), kind: NodeKind::Class, file_path: "b.rs".into(), start_line: 5 },
    ]);
}

#[test]
fn zut_first_definition_after_import_is_representative() {
    let matches = verify_segment_names(names(&["A"]), 1, |_| {
        Ok(vec![node("A", "import", "a.rs", 1), node("A", "function", "b.rs", 7)])
    })
    .unwrap();

    assert_eq!(matches, vec![
        SegmentMatch { name: "A".into(), kind: NodeKind::Function, file_path: "b.rs".into(), start_line: 7 },
    ]);
}

#[test]
fn zut_first_definition_in_lookup_order_is_not_resorted() {
    let matches = verify_segment_names(names(&["A"]), 1, |_| {
        Ok(vec![node("A", "function", "c.rs", 9), node("A", "class", "d.rs", 2)])
    })
    .unwrap();

    assert_eq!(matches, vec![
        SegmentMatch { name: "A".into(), kind: NodeKind::Function, file_path: "c.rs".into(), start_line: 9 },
    ]);
}

#[test]
fn zut_duplicate_names_are_looked_up_only_once() {
    let mut calls = Vec::new();
    let matches = verify_segment_names(names(&["gone", "gone", "A", "A", "B"]), 3, |name| {
        calls.push(name.to_string());
        Ok(match name {
            "gone" => vec![],
            "A" => vec![node("A", "function", "a.rs", 4)],
            "B" => vec![node("B", "class", "b.rs", 5)],
            _ => panic!("unexpected lookup: {name}"),
        })
    })
    .unwrap();

    assert_eq!(calls, ["gone", "A", "B"]);
    assert_eq!(matches, vec![
        SegmentMatch { name: "A".into(), kind: NodeKind::Function, file_path: "a.rs".into(), start_line: 4 },
        SegmentMatch { name: "B".into(), kind: NodeKind::Class, file_path: "b.rs".into(), start_line: 5 },
    ]);
}

#[test]
fn zut_lookup_error_is_returned_and_stops_the_walk() {
    let mut calls = Vec::new();
    let result = verify_segment_names(names(&["A", "bad", "B"]), 3, |name| {
        calls.push(name.to_string());
        match name {
            "A" => Ok(vec![node("A", "function", "a.rs", 4)]),
            "bad" => Err("lookup failed".into()),
            _ => panic!("lookup after error: {name}"),
        }
    });

    assert_eq!(result, Err("lookup failed".into()));
    assert_eq!(calls, ["A", "bad"]);
}
