// codechi:test zut
//! `JsBlockIndex`: line offsets and the innermost block open at an offset.

use super::js_block_index::JsBlockIndex;

#[test]
fn zut_js_block_index_block_at() {
    // Offsets: x0 {1 y3 {4 z6 }8 }10 w11 {12, length 13.
    let index = JsBlockIndex::read("x{ y{ z } }w{");
    for (offset, expected) in [
        (0, None),
        (1, None),
        (2, Some((1, 10))),
        (5, Some((4, 8))),
        (8, Some((4, 8))),
        (9, Some((1, 10))),
        (11, None),
        (13, Some((12, 13))),
    ] {
        assert_eq!(index.block_at(offset), expected, "{offset}");
    }
    let stray = JsBlockIndex::read("}{a");
    assert_eq!(stray.block_at(1), None);
    assert_eq!(stray.block_at(2), Some((1, 3)));
}

#[test]
fn zut_js_block_index_offset() {
    let index = JsBlockIndex::read("ab\ncd\n");
    for (line, column, expected) in [(1, 1, 1), (2, 0, 3), (3, 0, 6), (4, 2, 8), (0, 0, 6)] {
        assert_eq!(index.offset(line, column), expected, "{line}:{column}");
    }
}
