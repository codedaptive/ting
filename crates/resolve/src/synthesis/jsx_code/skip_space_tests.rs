// codechi:test zut
use super::skip_space::skip_space;

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

#[test]
fn stops_at_the_first_char_that_is_not_space() {
    // 4fdda779 jsx-code.ts:66-69
    assert_eq!(skip_space(&chars(" \t\nx"), 0), 3);
    assert_eq!(skip_space(&chars("ab"), 1), 1);
}

#[test]
fn stops_at_the_end() {
    // 4fdda779 jsx-code.ts:67: `k < src.length`.
    assert_eq!(skip_space(&chars("a  "), 1), 3);
}
