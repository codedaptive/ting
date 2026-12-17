// codechi:test rit
use super::*;
#[test]
fn complete_note_never_offers_read_as_a_fallback() {
    let n = explore_completeness_notes(4, &[], &[]);
    assert_eq!(n.len(), 1);
    assert!(n[0].contains("Complete source for 4 files"));
    assert!(!n[0].contains("Reserve Read"));
}
