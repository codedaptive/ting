// codechi:test zut
use super::regex_end::regex_end;

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

#[test]
fn finds_the_closing_slash() {
    // 4fdda779 jsx-code.ts:92
    assert_eq!(regex_end(&chars("/ab/g"), 0), Some(3));
}

#[test]
fn a_slash_in_a_class_or_escaped_does_not_close() {
    // 4fdda779 jsx-code.ts:87-92: `[/]` and `\/` are part of the regex.
    assert_eq!(regex_end(&chars("/[/]/"), 0), Some(4));
    assert_eq!(regex_end(&chars("/a\\/b/"), 0), Some(5));
}

#[test]
fn none_when_the_line_or_text_ends_first() {
    // 4fdda779 jsx-code.ts:86, 89, 94
    assert_eq!(regex_end(&chars("/ab\n/"), 0), None);
    assert_eq!(regex_end(&chars("/a\\\n/"), 0), None);
    assert_eq!(regex_end(&chars("/ab"), 0), None);
}
