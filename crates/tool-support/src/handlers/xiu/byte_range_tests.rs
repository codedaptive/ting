// codechi:test zut
use super::byte_range::byte_range;

#[test]
fn zut_byte_range() {
    // name, bytes, start line, start column, end line, end column, expected (start byte, end byte)
    let cases: &[(&str, &[u8], u32, u32, u32, u32, (usize, usize))] = &[
        (
            "second line",
            b"fn a() {}\nfn b() {}\n",
            2,
            0,
            2,
            9,
            (10, 19),
        ),
        ("first line", b"fn a() {}\nfn b() {}\n", 1, 0, 1, 9, (0, 9)),
        (
            "after a 2-byte and a 4-byte char",
            "x\né😀fn c\n".as_bytes(),
            2,
            3,
            2,
            7,
            (8, 12),
        ),
        (
            "column inside a surrogate pair rounds down",
            "x\né😀fn c\n".as_bytes(),
            2,
            1,
            2,
            2,
            (4, 4),
        ),
        (
            "column past the line's end",
            b"ab\ncd\n",
            1,
            0,
            1,
            99,
            (0, 2),
        ),
        (
            "column past the last line's end, no final newline",
            b"ab\ncd",
            2,
            0,
            2,
            99,
            (3, 5),
        ),
        ("line past the last", b"ab\ncd\n", 2, 0, 9, 0, (3, 6)),
        ("line 0 reads as line 1", b"ab\ncd\n", 0, 1, 1, 2, (1, 2)),
        (
            "an invalid run before the column",
            b"x\n\xe2\x82 fn c\n",
            2,
            2,
            2,
            2,
            (5, 5),
        ),
        (
            "two separate invalid bytes",
            b"\xff\xfeab",
            1,
            2,
            1,
            3,
            (2, 3),
        ),
    ];
    for &(name, bytes, start_line, start_col, end_line, end_col, expected) in cases {
        assert_eq!(
            byte_range(bytes, start_line, start_col, end_line, end_col),
            expected,
            "{name}"
        );
    }
}
