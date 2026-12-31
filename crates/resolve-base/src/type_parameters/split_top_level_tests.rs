// codechi:test zut
//! Splitting a bracket group at its top-level commas.

use super::split_top_level::split_top_level;

#[test]
fn nested_commas_do_not_split() {
    assert_eq!(
        split_top_level("A, B<C, D>, E", true),
        ["A", " B<C, D>", " E"]
    );
    assert_eq!(
        split_top_level("F[_]: Monad, A", false),
        ["F[_]: Monad", " A"]
    );
    assert_eq!(split_top_level("f(a, b), c", false), ["f(a, b)", " c"]);
}

#[test]
fn an_arrow_does_not_close_a_group() {
    assert_eq!(
        split_top_level("A: Fn() -> B, C", true),
        ["A: Fn() -> B", " C"]
    );
}

#[test]
fn empty_is_one_empty_item() {
    assert_eq!(split_top_level("", true), [""]);
}
