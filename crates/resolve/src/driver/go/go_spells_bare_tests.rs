// codechi:test zut
use super::go_spells_bare;

#[test]
fn a_whole_word_after_a_space_or_at_the_start_is_bare() {
    // Fork name-matcher.ts:3123, `(?<![\w.])name\b`.
    assert!(go_spells_bare("x := Node{}", "Node"));
    assert!(go_spells_bare("Node", "Node"));
    assert!(go_spells_bare("ast.Node, Node", "Node"));
}

#[test]
fn a_selector_or_a_longer_word_is_not_bare() {
    // Fork name-matcher.ts:3123.
    assert!(!go_spells_bare("ast.Node", "Node"));
    assert!(!go_spells_bare("Nodes", "Node"));
    assert!(!go_spells_bare("_Node", "Node"));
}
