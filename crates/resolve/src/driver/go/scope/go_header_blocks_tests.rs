// codechi:test zit
use super::{go_header_blocks, read_go_scopes};

#[test]
fn the_block_ending_the_header_line() {
    // Fork name-matcher.ts:3662-3681.
    let index = read_go_scopes("if x := f(); x {\n}\n");
    assert_eq!(go_header_blocks(&index, 3), vec![(15, 17)]);
}

#[test]
fn an_else_chain_keeps_the_header_names() {
    let index = read_go_scopes("if x {\n} else if y {\n} else {\n}\n");
    assert_eq!(go_header_blocks(&index, 3), vec![(5, 7), (19, 21), (28, 30)]);
}

#[test]
fn a_composite_literal_brace_in_the_header_is_skipped() {
    let index = read_go_scopes("for _, v := range []T{a} {\n}\n");
    assert_eq!(go_header_blocks(&index, 7), vec![(25, 27)]);
}

#[test]
fn a_closing_brace_first_ends_the_search() {
    let index = read_go_scopes("x }");
    assert_eq!(go_header_blocks(&index, 0), Vec::<(usize, usize)>::new());
}
