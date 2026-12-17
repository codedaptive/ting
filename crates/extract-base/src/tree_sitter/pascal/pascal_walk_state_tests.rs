// codechi:test zut
use super::PascalWalkState;

// tree-sitter.ts:895-921: no index until the first `defProc`, no scope, no text read, depth 0, nothing held.
#[test]
fn a_new_state_holds_the_forks_initial_values() {
    let state = PascalWalkState::default();
    assert!(state.method_index.is_none());
    assert!(state.scopes.is_empty());
    assert!(state.text_routines.is_none());
    assert!(state.source_lines.is_none());
    assert!(state.tree_broken.is_none());
    assert_eq!(state.with_depth, 0);
    assert!(state.data_name_sets.is_empty());
    assert!(state.reads.is_empty());
    assert!(state.assigned.is_empty());
}
