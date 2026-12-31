// codechi:test zit
use super::{go_block_at, read_go_scopes};

#[test]
fn innermost_block_open_before_the_offset() {
    // Fork name-matcher.ts:3632-3642. Braces of "a{b{c}d}e" at 1, 3, 5, 7.
    let index = read_go_scopes("a{b{c}d}e");
    assert_eq!(go_block_at(&index, 2), Some((1, 7)));
    assert_eq!(go_block_at(&index, 4), Some((3, 5)));
    assert_eq!(go_block_at(&index, 6), Some((1, 7)));
}

#[test]
fn outside_every_block_is_none() {
    let index = read_go_scopes("a{b{c}d}e");
    assert_eq!(go_block_at(&index, 0), None);
    assert_eq!(go_block_at(&index, 1), None);
    assert_eq!(go_block_at(&index, 8), None);
}

#[test]
fn unclosed_block_runs_to_the_end() {
    let index = read_go_scopes("x{y");
    assert_eq!(go_block_at(&index, 2), Some((1, 3)));
}
