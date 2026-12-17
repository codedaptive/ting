// codechi:test zut
use super::js_parameter_list_names::js_parameter_list_names;

// Expectations read off the fork's pattern, 4fdda779 name-matcher.ts:13792-13796 with localBindingPatterns' `param`
// (:14062-14067) and PARAM_PART (:14028-14036).

#[test]
fn earlier_parameter_with_generic_type_holding_a_comma() {
    assert!(js_parameter_list_names("function f(a: Map<K, V>, Card) {", "Card"));
}

#[test]
fn earlier_parameter_with_arrow_default() {
    assert!(js_parameter_list_names("const g = (cmp = (a, b) => a - b, Card) => 1", "Card"));
}

#[test]
fn parameter_property_modifiers() {
    assert!(js_parameter_list_names("constructor(private readonly Card: Store) {", "Card"));
}

#[test]
fn return_type_holding_an_object_type() {
    assert!(js_parameter_list_names("delta(Card): { removed: T[] } {", "Card"));
}

#[test]
fn call_arguments_are_no_parameter_list() {
    assert!(!js_parameter_list_names("render(a, Card);", "Card"));
}

#[test]
fn string_argument_before_the_name_is_no_parameter() {
    assert!(!js_parameter_list_names("f('x', Card) {", "Card"));
}

#[test]
fn control_flow_head_is_no_parameter_list() {
    assert!(!js_parameter_list_names("while (Card) {", "Card"));
    assert!(!js_parameter_list_names("for  (Card) {", "Card"));
}

#[test]
fn keyword_suffix_of_a_longer_name_still_opens_a_list() {
    assert!(js_parameter_list_names("modif (Card) {", "Card"));
}

#[test]
fn name_prefix_of_a_longer_parameter_does_not_count() {
    assert!(!js_parameter_list_names("function f(Cards) {", "Card"));
}

/// Many `(` in one text, whose walks share parameter heads: the answer is still whether some list names the name.
#[test]
fn many_lists_in_one_text() {
    let calls = "function g() { a.call(this, b), c.apply(this, d), e(this); }\n".repeat(4);
    let typed_this = format!("{calls}function f(this: Foo, x) {{");
    let rows: [(&str, &str, &str, bool); 4] = [
        ("call arguments naming the name, no list", &calls, "this", false),
        ("a typed `this` parameter after the calls", &typed_this, "this", true),
        ("second parameter after a nested call", "f(g(a, b), function (b, name) {", "name", true),
        // The walk from `g(` runs from `w` past the bare `]` to `z`; the walk from `f(` reaches `z` the same way.
        ("second parameter of a list sharing a head", "g(w); function f(a, name) {} ], z", "name", true),
    ];
    for (case, text, name, expected) in rows {
        assert_eq!(js_parameter_list_names(text, name), expected, "{case}");
    }
}
