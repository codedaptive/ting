use extract_pascal_walker::pascal_grammar;

fn native_tree_dump(source: &str) -> (String, bool) {
    fn walk(node: ::tree_sitter::Node, depth: usize, out: &mut String) {
        let (s, e) = (node.start_position(), node.end_position());
        let missing = if node.is_missing() { " MISSING" } else { "" };
        let named = u8::from(node.is_named());
        out.push_str(&format!("{depth} {} {named} {}:{}-{}:{}{missing}\n", node.kind(), s.row, s.column, e.row, e.column));
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            walk(child, depth + 1, out);
        }
    }
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&pascal_grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let mut out = String::new();
    walk(tree.root_node(), 0, &mut out);
    (out, tree.root_node().has_error())
}

#[test]
fn native_pascal_trees_match_the_forks_wasm() {
    let fixtures = [
        (
            "unit.pas",
            include_str!("../../extract-pascal/fixtures/unit.pas"),
            include_str!("../../extract-pascal/fixtures/unit.pas.wasm-tree"),
        ),
        (
            "class.pas",
            include_str!("../../extract-pascal/fixtures/class.pas"),
            include_str!("../../extract-pascal/fixtures/class.pas.wasm-tree"),
        ),
        (
            "program.pas",
            include_str!("../../extract-pascal/fixtures/program.pas"),
            include_str!("../../extract-pascal/fixtures/program.pas.wasm-tree"),
        ),
    ];
    for (name, source, expected) in fixtures {
        let (actual, has_error) = native_tree_dump(source);
        assert!(!has_error, "{name} parses with an error");
        assert_eq!(actual, expected, "{name}");
    }
}
