// codechi:test zit
use super::{js_regex, js_view};

fn view(s: &str) -> Vec<u8> {
    js_view(&s.encode_utf16().collect::<Vec<u16>>())
}

#[test]
fn space_class_takes_the_unicode_spaces_and_dot_stops_at_carriage_return() {
    let re = js_regex(r"a\sb", "").unwrap();
    assert!(re.is_match(&view("a\u{a0}b")));
    assert!(!re.is_match(&view("aéb")));
    let dot = js_regex(r"^x.*$", "").unwrap();
    assert!(dot.is_match(&view("x yz")));
    assert!(!dot.is_match(&view("x y\r")));
}

#[test]
fn classes_keep_space_escapes_and_literal_brackets() {
    let re = js_regex(r"^[\s\S]+$", "").unwrap();
    assert!(re.is_match(&view("a\n\r é")));
    let brackets = js_regex(r"[^\s\w()[\]]", "").unwrap();
    assert!(brackets.is_match(b"+"));
    assert!(!brackets.is_match(b"a( [] )"));
}

#[test]
fn word_and_boundary_are_ascii_and_m_reads_lines() {
    let re = js_regex(r"\bfoo\b", "").unwrap();
    assert!(re.is_match(&view("é foo é")));
    let lines = js_regex(r"^b$", "m").unwrap();
    assert!(lines.is_match(b"a\r\nb\r\nc"));
}
