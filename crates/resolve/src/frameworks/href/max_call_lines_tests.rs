// codechi:test zut
use super::max_call_lines::MAX_CALL_LINES;

// Fork frameworks/expo-router.ts:167: `MAX_CALL_LINES = 12`.
#[test]
fn zut_a_call_spans_at_most_twelve_lines() {
    assert_eq!(MAX_CALL_LINES, 12);
}
