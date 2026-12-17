// codechi:test zut
use super::inline_verdict;

#[test]
fn zut_inline_verdict() {
    let rows: [(&[&'static str], bool, Option<&str>); 9] = [
        (&[], false, None),
        (&[], true, Some("side-effect-arg")),
        (&["not-single-statement"], true, Some("side-effect-arg")),
        (&["not-single-statement"], false, Some("not-single-statement")),
        (&["multi-return", "not-single-statement"], true, Some("multi-return")),
        (&["defer", "captures"], true, Some("defer")),
        (&["spawn"], false, Some("spawn")),
        (&["captures"], true, Some("captures")),
        (&["multi-return"], false, Some("multi-return")),
    ];
    for (reasons, side_effect_arg, expected) in rows {
        assert_eq!(inline_verdict(reasons, side_effect_arg), expected, "{reasons:?} {side_effect_arg}");
    }
}
