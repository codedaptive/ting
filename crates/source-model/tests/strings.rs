use source_model::js::*;

#[test]
fn spaces_and_words() {
    for b in 0..=255 {
        assert_eq!(is_js_space(b), matches!(b, 9..=13 | 32 | 160));
        assert_eq!(is_word(b), b.is_ascii_alphanumeric() || b == b'_');
    }
    assert_eq!(word_end(b"_a9!", 0), 3);
    assert_eq!(word_end(b"_a9!", 3), 3);
    assert_eq!(word_end(b"", 0), 0);
    assert_eq!(js_trim(b"\xa0 x y\r"), b"x y");
    assert!(js_trim(b" \n").is_empty());
    assert!(js_trim(b"").is_empty());
    assert_eq!(js_trim_units(&[0xfeff, 0x1234, 0x3000]), &[0x1234]);
    assert!(js_trim_units(&[0x2028, 9]).is_empty());
    assert!(js_trim_units(&[]).is_empty());
}

#[test]
fn offsets_and_ranges() {
    assert_eq!(index_of(b"abab", b"ab", 1), Some(2));
    assert_eq!(index_of(b"ab", b"", 2), Some(2));
    assert_eq!(index_of(b"ab", b"", 3), None);
    assert_eq!(index_of(b"a", b"ab", 0), None);
    assert_eq!(line_ranges(b""), [(0, 0)]);
    assert_eq!(line_ranges(b"a\r\n\n"), [(0, 2), (3, 3), (4, 4)]);
    assert_eq!(line_starts(b""), [0]);
    let starts = line_starts(b"a\r\n\n");
    assert_eq!(starts, [0, 3, 4]);
    for (offset, expected) in [(0, 1), (2, 1), (3, 2), (4, 3), (99, 3)] {
        assert_eq!(line_number(&starts, offset), expected);
    }
    assert_eq!(line_number(&[], 1), 1);
    for i in 0..=4 {
        assert_eq!(is_line_start(b"a\r\n", i), matches!(i, 0 | 2 | 3));
    }
}

#[test]
fn spans_and_comments() {
    let mut units = [65, 13, 10, 0x141, 66];
    blank_units(&mut units, 1, 99, b"A\r\n");
    assert_eq!(units, [65, 13, 10, 32, 32]);
    blank_units(&mut units, 4, 1, b"");
    assert_eq!(units, [65, 13, 10, 32, 32]);
    assert_eq!(strip_line_comment(b"x//a//b"), b"x");
    assert_eq!(strip_line_comment(b"x//a\r"), b"x//a\r");
    assert_eq!(strip_line_comment(b"x"), b"x");
    assert_eq!(strip_line_comment(b""), b"");
}

#[test]
fn matching_boundaries() {
    assert_eq!(js_view(&[65, 0xA0, 0x1234]), [65, 160, 255]);
    assert_eq!(paren_group_end(b"(())", 0, 2), Some(4));
    assert_eq!(paren_group_end(b"(", 0, 2), None);
    assert_eq!(quoted_paren_close(b"(')')", 0), Some(4));
    assert!(js_regex("(", "").is_none());
    assert_eq!(paren_group_end(b"()", 0, 0), None);
    assert_eq!(quoted_paren_close(b"(')", 0), None);
    let re = js_regex("aa", "").unwrap();
    let units = |s: &str| s.encode_utf16().collect::<Vec<_>>();
    assert_eq!(js_replace_all(&units("aaaaa"), &re, |_| units("b")), units("bba"));
    assert_eq!(js_replace_all(&units("x"), &re, |_| panic!()), units("x"));
}
