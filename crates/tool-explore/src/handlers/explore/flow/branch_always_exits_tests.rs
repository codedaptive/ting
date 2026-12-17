// codechi:test zit
use super::branch_fixture_tests::{find, parse};
use super::*;
#[test]
fn only_a_block_ending_in_an_unconditional_exit_constrains_later_flow() {
    let text = "function f() { if (x) { run(); return; } }";
    let tree = parse("typescript", text);
    let n = find(tree.root_node(), "if_statement")
        .child_by_field_name("consequence")
        .unwrap();
    assert!(branch_always_exits(n, text, "typescript"));
    assert!(!branch_always_exits(
        find(tree.root_node(), "if_statement"),
        text,
        "typescript"
    ));
}
