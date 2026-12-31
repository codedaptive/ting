// codechi:test rit
use super::refusal_words;
use ::builder::RefusalReason;

#[test]
fn zut_refusal_words() {
    for (reason, expected) in [
        (
            RefusalReason::OutsideRoot,
            "This path is outside the project's folder.",
        ),
        (
            RefusalReason::NotIndexable,
            "Ting does not index this kind of file.",
        ),
        (
            RefusalReason::Ignored,
            "The project's ignore rules leave this path out of the index.",
        ),
        (RefusalReason::NotRead, "not read"),
    ] {
        assert_eq!(refusal_words(reason), expected, "{reason:?}");
    }
}
