// codechi:test zit
use super::super::branch_fixture_tests::{find, parse};
use super::branch_case_csharp_section::branch_case_csharp_section;

#[test]
fn a_default_csharp_section_is_named_by_the_switch_value() {
    let text = "class C { void F(string kind) { switch (kind) { default: Stop(); break; } } }";
    let tree = parse("csharp", text);
    let section = find(tree.root_node(), "switch_section");
    let body = find(section, "expression_statement");
    assert_eq!(
        branch_case_csharp_section(section, body, text)
            .unwrap()
            .text,
        "kind: default"
    );
}
