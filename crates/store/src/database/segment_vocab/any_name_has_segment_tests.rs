// codechi:test zut
use super::any_name_has_segment::any_name_has_segment;

#[test]
fn zut_segment_vocab_any_name_has_segment() {
    for (names, expected) in [
        (&[][..], false),
        (&["a"][..], false),
        (&["42"][..], false),
        (&["b_c"][..], false),
        (&["x1"][..], true),
        (&["userId"][..], true),
        (&["a", "userId"][..], true),
    ] {
        assert_eq!(any_name_has_segment(names.iter().copied()), expected, "{names:?}");
    }
}
