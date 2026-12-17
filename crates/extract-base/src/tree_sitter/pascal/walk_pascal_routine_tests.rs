// codechi:test zut
use super::pascal_test_extractor_tests_support::{contains, extract, node, reference};
use ::shared::{EdgeKind, NodeKind};

// tree-sitter.ts:9318-9365
#[test]
fn pascal_nested_routines_own_their_calls_and_are_contained_by_outer() {
    let result = extract("unit Test;\ninterface\nimplementation\nprocedure Outer;\n  procedure Inner;\n  begin\n    Work(1);\n  end;\nbegin\n  Inner();\nend;\nend.");
    let outer = node(&result, NodeKind::Function, "Outer", 4, 4);
    let inner = node(&result, NodeKind::Function, "Outer::Inner", 5, 8);
    assert_eq!(inner.name, "Inner");
    contains(&result, outer, inner);
    reference(&result, inner, "Work", EdgeKind::Calls, 7);
    reference(&result, outer, "Inner", EdgeKind::Calls, 10);
}
