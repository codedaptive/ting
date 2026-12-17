// codechi:test zut
use super::line_end::line_end;

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

#[test]
fn stops_at_a_line_feed_or_a_carriage_return() {
    // 4fdda779 jsx-code.ts:76-79: c !== 10 && c !== 13.
    assert_eq!(line_end(&chars("ab\ncd"), 0), 2);
    assert_eq!(line_end(&chars("ab\r\ncd"), 0), 2);
    assert_eq!(line_end(&chars("ab\ncd"), 2), 2);
}

#[test]
fn runs_to_the_end_without_a_break() {
    // 4fdda779 jsx-code.ts:77: `k < src.length`.
    assert_eq!(line_end(&chars("abc"), 1), 3);
}
