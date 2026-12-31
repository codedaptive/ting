// codechi:test zut
use super::cpp_lexemes;

#[test]
fn finds_comments_and_literals_in_order() {
    let view = b"a // c \\\n d\nb /* x */ \"s\\\"\" 'c' 1'000";
    let got = cpp_lexemes(view);
    let texts: Vec<&[u8]> = got.iter().map(|&(s, e, _)| &view[s..e]).collect();
    assert_eq!(texts, vec![&b"// c \\\n d"[..], b"/* x */", b"\"s\\\"\"", b"'c'"]);
    assert_eq!(got.iter().map(|g| g.2).collect::<Vec<_>>(), vec![true, true, false, false]);
}

#[test]
fn an_unclosed_comment_or_literal_runs_to_the_end() {
    assert_eq!(cpp_lexemes(b"x /* open"), vec![(2, 9, true)]);
    assert_eq!(cpp_lexemes(b"x \"open\nmore"), vec![(2, 12, false)]);
}
