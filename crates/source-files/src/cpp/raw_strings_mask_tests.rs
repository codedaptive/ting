// codechi:test zit
use super::RawStrings;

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
        assert_eq!(raw.spans, vec![(start, end)], "{prefix}");
        let masked = String::from_utf16_lossy(&raw.masked);
        assert_eq!(&masked[end..], "; y");
        assert!(masked[start..end].chars().all(|c| c == '\0' || c == '\r' || c == '\n'), "{prefix}");
    }
}

#[test]
fn skips_openers_in_comments_literals_and_words() {
    let src = "// R\"A(\n/* LR\"B( */ \"R\\\"C(\" 1'000 FOOR\"D(x)D\"";
    assert!(RawStrings::mask(&units(src)).spans.is_empty());
}

#[test]
fn an_unterminated_literal_runs_to_the_end_and_a_long_delimiter_opens_none() {
    let raw = RawStrings::mask(&units("a R\"TAG(\nrest"));
    assert_eq!(raw.spans, vec![(2, 13)]);
    let sixteen = "R\"SIXTEEN_CHARS___(x)SIXTEEN_CHARS___\"";
    assert_eq!(RawStrings::mask(&units(sixteen)).spans.len(), 1);
    let seventeen = "R\"SEVENTEEN_CHARS__(x)SEVENTEEN_CHARS__\"";
    assert!(RawStrings::mask(&units(seventeen)).spans.is_empty());
}
