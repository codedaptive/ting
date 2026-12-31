// codechi:test zit
use super::pascal_named_child;

fn parse(source: &str) -> tree_sitter::Tree {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_pascal::LANGUAGE.into()).unwrap();
    parser.parse(source, None).unwrap()
}

#[test]
fn finds_the_first_named_child_of_the_kind() {
    let source = "unit Test;\ninterface\nimplementation\nend.";
    let tree = parse(source);
    let unit = tree.root_node().named_child(0).unwrap();
    assert_eq!(unit.kind(), "unit");
    let name = pascal_named_child(unit, "moduleName").unwrap();
    assert_eq!(&source[name.byte_range()], "Test");
    assert_eq!(pascal_named_child(unit, "implementation").unwrap().start_position().row, 2);
}

#[test]
fn a_kind_no_direct_named_child_has_is_none() {
    let tree = parse("unit Test;\ninterface\nimplementation\nend.");
    let unit = tree.root_node().named_child(0).unwrap();
    assert!(pascal_named_child(unit, "declUses").is_none());
    // `identifier` sits under `moduleName`, not directly under the unit.
    assert!(pascal_named_child(unit, "identifier").is_none());
}
