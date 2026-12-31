// codechi:test zut
use super::pascal_test_extractor_tests_support::{contains, extract, node};
use ::shared::NodeKind;

// tree-sitter.ts:9005-9018: one variable per `declVar`, named by its first name (getChildByField's first match).
#[test]
fn each_var_declaration_is_one_variable_named_by_its_first_name() {
    let result = extract("unit Test;\ninterface\nvar\n  Count, Total: Integer;\n  Name: string;\nimplementation\nend.");
    let file = node(&result, NodeKind::File, "Test.pas", 1, 7);
    for (name, line) in [("Count", 4), ("Name", 5)] {
        let variable = node(&result, NodeKind::Variable, name, line, line);
        assert_eq!(variable.name, name);
        contains(&result, file, variable);
    }
    assert!(!result.nodes.iter().any(|n| n.name == "Total"));
    assert_eq!(result.nodes.iter().filter(|n| n.kind == NodeKind::Variable).count(), 2);
}
