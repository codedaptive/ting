// codechi:test rit
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

use super::line_owners::LineOwners;

fn spanning(id: &str, kind: NodeKind, (start, end): (u32, u32), (start_column, end_column): (u32, u32)) -> Node {
    let mut n = node(id, kind, id, id, "src/main.jsx", Language::Jsx, start);
    n.end_line = end;
    n.start_column = start_column;
    n.end_column = end_column;
    n
}

#[test]
fn a_value_sharing_its_line_with_a_statement_leaves_it_to_no_one() {
    // 4fdda779 callback-synthesizer.ts:2679-2690: `const root = createRoot(el); root.render(<App />)`.
    let lines = ["const root = createRoot(el); root.render(<App />);", ""];
    let nodes = [
        spanning("file", NodeKind::File, (1, 2), (0, 0)),
        spanning("root", NodeKind::Constant, (1, 1), (6, 27)),
    ];
    let owners = LineOwners::new(&nodes, &lines);
    assert_eq!(owners.owns("root", 1), Some(false));
    assert_eq!(owners.owns("file", 1), Some(false));
    assert_eq!(owners.owns("file", 2), Some(true));
}

#[test]
fn a_top_level_value_owns_its_lines_and_a_function_owns_none_by_line() {
    // 4fdda779 callback-synthesizer.ts:2650-2656, 2676-2678: `const ICONS = { a: <Icon /> }`.
    let lines = ["export const ICONS = { a: <Icon /> };", "function F() { return <Card/>; }"];
    let nodes = [
        spanning("file", NodeKind::File, (1, 2), (0, 0)),
        spanning("icons", NodeKind::Constant, (1, 1), (13, 36)),
        spanning("f", NodeKind::Function, (2, 2), (0, 33)),
        spanning("inner", NodeKind::Variable, (2, 2), (15, 20)),
    ];
    let owners = LineOwners::new(&nodes, &lines);
    assert_eq!(owners.values.iter().map(|v| v.id.as_str()).collect::<Vec<_>>(), ["icons"]);
    assert_eq!(owners.owns("icons", 1), Some(true));
    assert_eq!(owners.owns("icons", 2), Some(false));
    assert_eq!(owners.owns("f", 2), None);
    assert!(owners.file.is_none(), "every line is held");
}

#[test]
fn a_typescript_file_node_owns_nothing() {
    // 4fdda779 callback-synthesizer.ts:2663: the file must be in a JSX language.
    let mut file = spanning("file", NodeKind::File, (1, 1), (0, 0));
    file.language = Language::Typescript;
    let owners = LineOwners::new(&[file], &["render(<App />);"]);
    assert!(owners.file.is_none());
    assert_eq!(owners.owns("file", 1), None);
}
