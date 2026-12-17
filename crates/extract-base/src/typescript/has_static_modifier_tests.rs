// codechi:test zit
// Fork 4fdda779 languages/typescript.ts:6-16: the member's own `static` keyword, never a member named `static`.
use super::has_static_modifier::has_static_modifier;
use super::parse_tsjs::{first_of_kind, parse};

#[test]
fn static_keyword_marks_ts_and_js_members() {
    for grammar in ["typescript", "javascript"] {
        let tree = parse(grammar, "class A { static run() {} }");
        assert!(has_static_modifier(first_of_kind(tree.root_node(), "method_definition")), "{grammar}");
    }
}

#[test]
fn member_named_static_is_not_static() {
    for grammar in ["typescript", "javascript"] {
        let tree = parse(grammar, "class A { static() {} }");
        assert!(!has_static_modifier(first_of_kind(tree.root_node(), "method_definition")), "{grammar}");
    }
}
