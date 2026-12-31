// codechi:test rit
use super::expand_context_tests::n;
use super::*;
use ::shared::NodeKind;
#[test]
fn note_is_honest_and_deduplicates_directories() {
    let text = build_low_confidence_note(&[n("a", NodeKind::Function), n("b", NodeKind::Function)]);
    assert!(text.contains(LOW_CONFIDENCE_MARKER));
    assert!(text.contains("not a complete answer"));
    assert_eq!(text.matches("`src`").count(), 1);
}
