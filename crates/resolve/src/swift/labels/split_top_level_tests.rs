// codechi:test zut
use super::split_top_level::split_top_level;

#[test]
fn brackets_generics_and_literals_hold_their_commas() {
    assert_eq!(
        split_top_level("a, f(b, c), d<e, f>, \"x, y\", [1, 2]"),
        ["a", "f(b, c)", "d<e, f>", "\"x, y\"", "[1, 2]"]
    );
}

#[test]
fn a_comparison_is_no_generic_list() {
    assert_eq!(split_top_level("a < b, c > d"), ["a < b", "c > d"]);
}

#[test]
fn nothing_gives_nothing_and_an_empty_tail_is_dropped() {
    assert!(split_top_level("  ").is_empty());
    assert_eq!(split_top_level("a,"), ["a"]);
}
