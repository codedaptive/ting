// codechi:test zit
use super::pascal_probe_tests_support::extract_signed;
use super::pascal_test_extractor_tests_support::{contains, extract, node, reference};
use ::shared::{EdgeKind, NodeKind};

// tree-sitter.ts:9352-9365: under a method, the nested routine is qualified under the method's node.
#[test]
fn a_routine_nested_in_a_method_is_qualified_under_it() {
    let result = extract("unit Test;\ninterface\ntype\n  TFoo = class\n    procedure Bar;\n  end;\nimplementation\nprocedure TFoo.Bar;\n  procedure Inner;\n  begin\n    Work(1);\n  end;\nbegin\n  Inner();\nend;\nend.");
    let method = node(&result, NodeKind::Method, "TFoo::Bar", 5, 5);
    let inner = node(&result, NodeKind::Function, "TFoo::Bar::Inner", 9, 12);
    contains(&result, method, inner);
    reference(&result, inner, "Work", EdgeKind::Calls, 11);
    reference(&result, method, "Inner", EdgeKind::Calls, 14);
}

#[test]
fn a_routine_nested_two_deep_is_qualified_under_both() {
    let result = extract("unit Test;\ninterface\nimplementation\nprocedure Outer;\n  procedure Mid;\n    procedure Inner;\n    begin\n    end;\n  begin\n  end;\nbegin\nend;\nend.");
    let mid = node(&result, NodeKind::Function, "Outer::Mid", 5, 10);
    let inner = node(&result, NodeKind::Function, "Outer::Mid::Inner", 6, 8);
    contains(&result, mid, inner);
}

// tree-sitter.ts:9359-9362: the signature the hooks read off the header, from the source as written when asked.
#[test]
fn the_signature_is_read_off_the_header_from_the_chosen_source() {
    let source = "program P;\nprocedure Outer;\n  procedure Old;\n  begin\n  end;\nbegin\nend;\nbegin\nend.";
    let written = extract_signed(source, true);
    let parsed = extract_signed(source, false);
    let signature = |result: &::shared::ExtractionResult| {
        result.nodes.iter().find(|n| n.qualified_name.ends_with("::Old") || n.qualified_name.ends_with("::New")).and_then(|n| n.signature.clone())
    };
    assert_eq!(signature(&written).as_deref(), Some("procedure Old;"));
    assert_eq!(signature(&parsed).as_deref(), Some("procedure New;"));
}
