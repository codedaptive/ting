// codechi:test rit
use super::reason_word::reason_word;
use ::extract::InlineReason;

#[test]
fn zut_reason_word() {
    let rows = [
        (InlineReason::Defer, "defer"),
        (InlineReason::Spawn, "spawn"),
        (InlineReason::Captures, "captures"),
        (InlineReason::MultiReturn, "multi-return"),
        (InlineReason::NotSingleStatement, "not-single-statement"),
    ];
    for (reason, expected) in rows {
        assert_eq!(reason_word(reason), expected, "{reason:?}");
    }
}
