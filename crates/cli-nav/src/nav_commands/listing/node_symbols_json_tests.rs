// codechi:test rit
//! `node_symbols_json`: one compact object and a newline; file, import and export nodes are not symbols; a file not
//! indexed has no symbols.

use super::node_symbols_json;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn node(kind: NodeKind, name: &str, qualified_name: &str, start_line: u32, end_line: u32) -> Node {
    Node {
        id: name.into(),
        kind,
        name: name.into(),
        qualified_name: qualified_name.into(),
        file_path: "src/a.ts".into(),
        language: Language::Typescript,
        start_line,
        end_line,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

#[test]
fn zut_node_symbols_json() {
    let nodes = [
        node(NodeKind::File, "a.ts", "src/a.ts", 1, 30),
        node(NodeKind::Import, "fs", "fs", 1, 1),
        node(NodeKind::Function, "run", "run", 3, 9),
        node(NodeKind::Export, "run", "run", 3, 9),
        node(NodeKind::Method, "go", "Box::go", 12, 20),
        node(NodeKind::EnumMember, "Red", "Color::Red", 22, 22),
    ];
    for (path, given, expected) in [
        (
            "src/a.ts",
            Some(&nodes[..]),
            concat!(
                r#"{"path":"src/a.ts","indexed":true,"symbols":["#,
                r#"{"name":"run","kind":"function","qualifiedName":"run","startLine":3,"endLine":9},"#,
                r#"{"name":"go","kind":"method","qualifiedName":"Box::go","startLine":12,"endLine":20},"#,
                r#"{"name":"Red","kind":"enum_member","qualifiedName":"Color::Red","startLine":22,"endLine":22}]}"#,
                "\n"
            ),
        ),
        (
            "x.ts",
            None,
            "{\"path\":\"x.ts\",\"indexed\":false,\"symbols\":[]}\n",
        ),
    ] {
        let mut out = Vec::new();
        node_symbols_json(path, given, &mut out).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{path}");
    }
}
