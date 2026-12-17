// codechi:test zit
use super::super::branch_fixture_tests::{find, parse};
use super::branch_case_csharp_arm::branch_case_csharp_arm;

#[test]
fn a_csharp_arm_pattern_is_never_the_guarded_statement() {
    let text =
        "class C { string F(string kind) { return kind switch { \"x\" => \"a\", _ => \"b\" }; } }";
    let tree = parse("csharp", text);
    let arm = find(tree.root_node(), "switch_expression_arm");
    let pattern = find(arm, "string_literal");
    assert!(branch_case_csharp_arm(arm, pattern, text).is_none());
}
