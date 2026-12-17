// codechi:test zit
// Fork 4fdda779 languages/typescript.ts:29-52, 213-241: a field's arrow or function expression, direct or in a
// call's arguments.
use super::callable_field_value::callable_field_value;
use super::parse_tsjs::{first_of_kind, parse};

fn value_kind(grammar: &str, field_kind: &str, source: &str) -> Option<String> {
    let tree = parse(grammar, source);
    callable_field_value(first_of_kind(tree.root_node(), field_kind)).map(|value| value.kind().to_string())
}

#[test]
fn direct_and_wrapped_function_values() {
    for (grammar, field) in [("typescript", "public_field_definition"), ("javascript", "field_definition")] {
        assert_eq!(value_kind(grammar, field, "class A { f = () => 1; }").as_deref(), Some("arrow_function"));
        assert_eq!(value_kind(grammar, field, "class A { f = function() {}; }").as_deref(), Some("function_expression"));
        assert_eq!(value_kind(grammar, field, "class A { f = throttle(1, () => 1); }").as_deref(), Some("arrow_function"));
    }
}

#[test]
fn plain_values_and_other_nodes_have_none() {
    assert_eq!(value_kind("typescript", "public_field_definition", "class A { f = make(1); }"), None);
    assert_eq!(value_kind("javascript", "field_definition", "class A { f = 0; }"), None);
    assert_eq!(value_kind("typescript", "method_definition", "class A { m() { return () => 1; } }"), None);
}
