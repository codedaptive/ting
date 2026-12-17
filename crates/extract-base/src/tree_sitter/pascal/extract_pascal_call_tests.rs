// codechi:test zut
use super::pascal_test_extractor_tests_support::{extract, node, reference};
use ::shared::{EdgeKind, NodeKind};

// extraction.test.ts:5773; tree-sitter.ts:9515-9546
#[test]
fn pascal_parenthesized_calls_include_system_names_and_calls_in_arguments() {
    let result = extract("unit Test;\ninterface\nimplementation\nprocedure Outer;\nbegin\n  WriteLn('hello');\n  Work(Nested(1));\nend;\nend.");
    let outer = node(&result, NodeKind::Function, "Outer", 4, 4);
    reference(&result, outer, "WriteLn", EdgeKind::Calls, 6);
    reference(&result, outer, "Work", EdgeKind::Calls, 7);
    reference(&result, outer, "Nested", EdgeKind::Calls, 7);
}
