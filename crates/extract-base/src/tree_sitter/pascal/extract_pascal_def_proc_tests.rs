// codechi:test zut
use super::pascal_test_extractor_tests_support::{contains, extract, node, reference};
use ::shared::{EdgeKind, NodeKind};

// extraction.test.ts:5773, 5786; tree-sitter.ts:9253-9281
#[test]
fn pascal_qualified_implementation_calls_belong_to_matching_method_not_namesake() {
    let result = extract("unit Test;\ninterface\ntype\n  TFoo = class\n    procedure Bar;\n  end;\n  TOther = class\n    procedure Bar;\n  end;\nimplementation\nprocedure TOther.Bar;\nbegin\n  WriteLn('hello');\nend;\nend.");
    let owner = node(&result, NodeKind::Class, "TOther", 7, 9);
    let method = node(&result, NodeKind::Method, "TOther::Bar", 8, 8);
    let namesake = node(&result, NodeKind::Method, "TFoo::Bar", 5, 5);
    assert_eq!(method.name, "Bar");
    contains(&result, owner, method);
    reference(&result, method, "WriteLn", EdgeKind::Calls, 13);
    assert!(!result.unresolved_references.iter().any(|r| r.from_node_id == namesake.id && r.reference_name == "WriteLn"));
    assert_eq!(result.nodes.iter().filter(|n| n.kind == NodeKind::Method && n.name == "Bar").count(), 2);
}
