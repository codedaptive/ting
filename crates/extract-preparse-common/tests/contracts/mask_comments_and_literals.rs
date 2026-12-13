use extract_preparse_common::mask::mask_comments_and_literals;

#[test]
fn turns_comments_and_literals_to_spaces_keeping_line_endings() {
    let units: Vec<u16> = "int a; // é\r\nchar *s = \"x{\";".encode_utf16().collect();
    let out = String::from_utf16_lossy(&mask_comments_and_literals(&units));
    assert_eq!(out, format!("int a;{}\r\nchar *s ={};", " ".repeat(5), " ".repeat(5)));
    assert_eq!(out.encode_utf16().count(), units.len());
}

#[test]
fn unterminated_lexemes_hide_the_rest_but_keep_line_breaks() {
    for text in ["x /* open", "x \"open\nmore"] {
        let units: Vec<_> = text.encode_utf16().collect();
        let out = mask_comments_and_literals(&units);
        let expected: String = text.chars().map(|c| if c == 'x' || c == '\n' { c } else { ' ' }).collect();
        assert_eq!(String::from_utf16_lossy(&out), expected);
    }
}
