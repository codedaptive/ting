// codechi:test zut
use super::GlobState;
use std::collections::HashSet;

#[test]
fn cargo_glob_state_identity_includes_captured_intervals() {
    let mut seen = HashSet::new();
    assert!(seen.insert(GlobState {
        position: 2,
        captures: vec![None]
    }));
    assert!(seen.insert(GlobState {
        position: 2,
        captures: vec![Some((0, 1))]
    }));
    assert_eq!(seen.len(), 2);
}
