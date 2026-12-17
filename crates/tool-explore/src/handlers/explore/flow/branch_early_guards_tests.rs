// codechi:test zit
use super::branch_fixture_tests::{find, parse};
use super::*;
#[test]
fn earlier_guard_exits_are_collected_in_reverse_for_the_outward_walk() {
    let text = "function f() { if (busy) return; if (gone) throw Error(); run(); }";
    let tree = parse("typescript", text);
    let block = find(tree.root_node(), "statement_block");
    let last = block.named_child(block.named_child_count() - 1).unwrap();
    let guards = branch_early_guards(block, last, text, "typescript");
    assert_eq!(
        guards.iter().map(|g| g.text.as_str()).collect::<Vec<_>>(),
        ["gone", "busy"]
    );
    assert!(guards.iter().all(|g| g.negated));
}
