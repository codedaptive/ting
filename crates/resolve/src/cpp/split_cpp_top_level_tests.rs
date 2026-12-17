// codechi:test zut
//! `split_cpp_top_level`: commas inside any bracket hold (fork `splitTopLevel`, cpp-type-aliases.ts:222-237).

use super::split_cpp_top_level::split_cpp_top_level;

#[test]
fn zut_split_keeps_bracketed_commas() {
    assert_eq!(
        split_cpp_top_level("typename T, Cmp<A, B> c, int (*f)(int, int), int N"),
        ["typename T", " Cmp<A, B> c", " int (*f)(int, int)", " int N"]
    );
}

#[test]
fn zut_split_of_no_comma_is_the_whole_text() {
    assert_eq!(split_cpp_top_level(""), [""]);
    assert_eq!(split_cpp_top_level("typename T"), ["typename T"]);
}
