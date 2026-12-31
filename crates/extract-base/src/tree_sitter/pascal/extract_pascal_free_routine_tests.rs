// codechi:test zit
use super::pascal_probe_tests_support::extract_signed;
use super::pascal_test_extractor_tests_support::{contains, extract, node, reference};
use ::shared::{EdgeKind, NodeKind};

// tree-sitter.ts:9283-9300: an implementation-only free routine is a function node made from its header.
#[test]
fn an_undeclared_free_routine_is_a_function_with_its_calls() {
    let result = extract("unit Test;\ninterface\nimplementation\nprocedure Helper;\nbegin\n  Work(1);\nend;\nend.");
    let file = node(&result, NodeKind::File, "Test.pas", 1, 8);
    let helper = node(&result, NodeKind::Function, "Helper", 4, 4);
    contains(&result, file, helper);
    reference(&result, helper, "Work", EdgeKind::Calls, 6);
}

// Indexed under its name: a second implementation of the same name adds its calls to the same node.
#[test]
fn a_second_implementation_of_the_name_finds_the_first() {
    let result = extract("unit Test;\ninterface\nimplementation\nprocedure Helper;\nbegin\nend;\nprocedure HELPER;\nbegin\n  Work(1);\nend;\nend.");
    let helper = node(&result, NodeKind::Function, "Helper", 4, 4);
    reference(&result, helper, "Work", EdgeKind::Calls, 9);
    assert_eq!(result.nodes.iter().filter(|n| n.kind == NodeKind::Function).count(), 1);
}

// The signature is the hooks' reading of the header.
#[test]
fn the_function_carries_the_headers_signature() {
    let result = extract_signed("program P;\nfunction Twice(A: Integer): Integer;\nbegin\nend;\nbegin\nend.", true);
    let twice = result.nodes.iter().find(|n| n.name == "Twice").unwrap();
    assert_eq!(twice.signature.as_deref(), Some("function Twice(A: Integer): Integer;"));
}

// A dotted name is a method's: with no declaration it makes no node, and the calls go to the current scope.
#[test]
fn an_undeclared_method_makes_no_node() {
    let result = extract("unit Test;\ninterface\nimplementation\nprocedure TFoo.Bar;\nbegin\n  Work(1);\nend;\nend.");
    let file = node(&result, NodeKind::File, "Test.pas", 1, 8);
    assert!(!result.nodes.iter().any(|n| n.name == "Bar" || n.name == "TFoo.Bar"));
    reference(&result, file, "Work", EdgeKind::Calls, 6);
}
