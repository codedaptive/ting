//! Symbol listings retain all rows, including those beyond the text tool's limit.

use cli_nav_listing::node_symbols_command;
use project_fake::FakeProject;
use serde_json::{json, Value};

fn indexed(count: u32) -> FakeProject {
    let path = "src/big.ts";
    let mut nodes = Vec::new();
    for i in 0..count {
        let (name, kind, line, end) = match i {
            0 => ("Widget".to_string(), "class", 1, 5),
            1 => ("work".to_string(), "method", 2, 4),
            _ => (format!("f{}", i - 2), "function", i * 3, i * 3 + 2),
        };
        let mut node = project_fake::node(&name, &name, kind, "typescript", path, line);
        node.end_line = end;
        node.qualified_name = if i == 1 { "Widget::work".into() } else { name };
        nodes.push(node);
    }
    let files = [project_fake::record(path, shared_model::Language::Typescript, "", count)];
    let rows = graph_data::StoreBatch { files: &files, nodes: &nodes, ..Default::default() };
    FakeProject::with_rows("/repo", &rows).unwrap()
}

fn json_node(project: &FakeProject, path: &str) -> Value {
    let mut out = Vec::new();
    assert_eq!(node_symbols_command(project, path, &mut out), Ok(0));
    let text = std::str::from_utf8(&out).unwrap().strip_suffix('\n').unwrap();
    assert!(!text.ends_with('\n'));
    serde_json::from_str(text).unwrap()
}

#[test]
fn zit_node_symbols_json_indexed_file() {
    let dir = indexed(252);
    for path in ["./src/big.ts", "BIG.TS"] {
        let result = json_node(&dir, path);
        assert_eq!(result.as_object().unwrap().keys().map(String::as_str).collect::<Vec<_>>(), ["path", "indexed", "symbols"]);
        assert_eq!(result["path"], "src/big.ts");
        assert_eq!(result["indexed"], true);
        let symbols = result["symbols"].as_array().unwrap();
        assert_eq!(symbols.len(), 252);
        for symbol in symbols {
            assert_eq!(symbol.as_object().unwrap().keys().map(String::as_str).collect::<Vec<_>>(), ["name", "kind", "qualifiedName", "startLine", "endLine"]);
        }
        assert!(symbols.windows(2).all(|pair| pair[0]["startLine"].as_u64().unwrap() <= pair[1]["startLine"].as_u64().unwrap()));
        for (index, expected) in [
            (0, json!({"name":"Widget", "kind":"class", "qualifiedName":"Widget", "startLine":1, "endLine":5})),
            (1, json!({"name":"work", "kind":"method", "qualifiedName":"Widget::work", "startLine":2, "endLine":4})),
            (2, json!({"name":"f0", "kind":"function", "qualifiedName":"f0", "startLine":6, "endLine":8})),
            (251, json!({"name":"f249", "kind":"function", "qualifiedName":"f249", "startLine":753, "endLine":755})),
        ] {
            assert_eq!(symbols[index], expected);
        }
    }
}

#[test]
fn zit_node_symbols_json_missing_file() {
    for dir in [indexed(1), FakeProject::new("/empty")] {
        assert_eq!(json_node(&dir, "nope/missing.ts"), json!({"path":"nope/missing.ts", "indexed":false, "symbols":[]}));
    }
}
