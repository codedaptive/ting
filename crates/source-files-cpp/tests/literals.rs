use source_model::cpp::literal_end;
use source_model::cpp::RawStrings;

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

#[test]
fn masks_raw_literals_with_any_prefix_keeping_line_endings() {
    for prefix in ["R", "LR", "u8R", "uR", "UR"] {
        let src = format!("x = {prefix}\"TAG(\r\nFOO(\r\n)TAG\"; y");
        let raw = RawStrings::mask(&units(&src));
        let start = 4;
        let end = src.find("; y").unwrap();
        assert_eq!(raw.restore(raw.masked.clone()), units(&src));
        let masked = String::from_utf16_lossy(&raw.masked);
        assert_eq!(&masked[end..], "; y");
        assert!(
            masked[start..end].chars().all(|c| c == '\0' || c == '\r' || c == '\n'),
            "{prefix}"
        );
    }
}

#[test]
fn skips_openers_in_comments_literals_and_words() {
    let src = "// R\"A(\n/* LR\"B( */ \"R\\\"C(\" 1'000 FOOR\"D(x)D\"";
    assert_eq!(RawStrings::mask(&units(src)).masked, units(src));
}

#[test]
fn an_unterminated_literal_runs_to_the_end_and_a_long_delimiter_opens_none() {
    let raw = RawStrings::mask(&units("a R\"TAG(\nrest"));
    assert!(raw.masked[2..].iter().all(|&c| c == 0 || c == 10));
    let sixteen = "R\"SIXTEEN_CHARS___(x)SIXTEEN_CHARS___\"";
    assert!(RawStrings::mask(&units(sixteen)).masked.iter().all(|&c| c == 0));
    let seventeen = "R\"SEVENTEEN_CHARS__(x)SEVENTEEN_CHARS__\"";
    assert_eq!(RawStrings::mask(&units(seventeen)).masked, units(seventeen));
}

#[test]
fn reads_strings_and_prefixed_character_literals() {
    assert_eq!(literal_end(b"\"a\\\"b\" x", 0), Some(6));
    assert_eq!(literal_end(b"u8'x' y", 0), Some(5));
    assert_eq!(literal_end(b"L'x'", 0), Some(4));
    assert_eq!(literal_end(b" 'x'", 1), Some(4));
}

#[test]
fn a_digit_separator_or_a_trailing_backslash_is_no_literal() {
    assert_eq!(literal_end(b"1'000", 1), None);
    assert_eq!(literal_end(b"\"ab\\", 0), None);
    assert_eq!(literal_end(b"\"ab", 0), Some(3));
    assert_eq!(literal_end(b"x", 0), None);
}
