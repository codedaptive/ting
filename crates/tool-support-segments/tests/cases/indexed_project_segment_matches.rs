use search_api::SegmentMatch;
use serde_json::json;
use shared_model::{Node, NodeKind};

use tool_support_segments::{verify_segment_names};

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
fn only_the_first_live_definition_of_each_name_spends_a_slot() {
    let proposals = names(&["gone", "file", "import", "gone", "B", "B", "A", "C"]);
    for limit in [0, 2] {
        let mut calls = Vec::new();
        let matches = verify_segment_names(proposals.clone(), limit, |name| {
            calls.push(name.to_string());
            Ok(match name {
                "gone" => vec![],
                "file" => vec![node(name, "file", "a.rs", 1)],
                "import" => vec![node(name, "import", "b.rs", 1)],
                "B" => vec![
                    node(name, "import", "z.rs", 1),
                    node(name, "function", "b.rs", 2),
                    node(name, "function", "a.rs", 1),
                ],
                "A" => vec![node(name, "class", "a.rs", 3)],
                _ => panic!("lookup past cap"),
            })
        })
        .unwrap();
        if limit == 0 {
            assert!(matches.is_empty() && calls.is_empty());
            continue;
        }
        assert_eq!(calls, ["gone", "file", "import", "B", "A"]);
        assert_eq!(
            matches,
            vec![
                SegmentMatch {
                    name: "B".into(),
                    kind: NodeKind::Function,
                    file_path: "b.rs".into(),
                    start_line: 2
                },
                SegmentMatch { name: "A".into(), kind: NodeKind::Class, file_path: "a.rs".into(), start_line: 3 }
            ]
        );
    }
}
#[test]
fn lookup_error_is_returned_and_stops_the_walk() {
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
