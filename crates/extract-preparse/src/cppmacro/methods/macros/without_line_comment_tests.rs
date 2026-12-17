// codechi:test zut
use super::without_line_comment;

fn cut(text: &str) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    String::from_utf16_lossy(without_line_comment(&units))
}

#[test]
fn cuts_at_the_comment_outside_literals() {
    assert_eq!(cut("#define A(x) x // note"), "#define A(x) x ");
    assert_eq!(cut("#define U(x) \"http://x\" // c"), "#define U(x) \"http://x\" ");
    assert_eq!(cut("#define B(x) x"), "#define B(x) x");
}
