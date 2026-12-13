use source_model::js::js_replace_all;
use source_model::js::paren_group_end;
use source_model::js::quoted_paren_close;
use source_model::js::{js_regex, js_view};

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

#[test]
fn one_byte_per_utf16_unit() {
    let units: Vec<u16> = "a é🌿\u{a0}".encode_utf16().collect();
    let view = js_view(&units);
    assert_eq!(view.len(), units.len());
    assert_eq!(&view[..2], b"a ");
    assert!(view[2] > 0x7F && view[3] > 0x7F && view[4] > 0x7F);
}

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

#[test]
fn keeps_non_ascii_units_and_reads_their_spaces() {
    let re = js_regex(r"\s+", "").unwrap();
    assert_eq!(
        String::from_utf16_lossy(&js_replace_all(&units("é\u{a0} 😀"), &re, |_| units("_"))),
        "é_😀"
    );
}

#[test]
fn skips_literals_and_escapes() {
    assert_eq!(quoted_paren_close(b"(a, \")\", ')') x", 0), Some(12));
    assert_eq!(quoted_paren_close(b"(\"\\\")\")", 0), Some(6));
    assert_eq!(quoted_paren_close(b"((a)", 0), None);
}

#[test]
fn matches_groups_up_to_the_depth() {
    assert_eq!(paren_group_end(b"(a(b)c) x", 0, 2), Some(7));
    assert_eq!(paren_group_end(b"(a(b(c))) x", 0, 2), None);
    assert_eq!(paren_group_end(b"(a(b(c))) x", 0, 3), Some(9));
    assert_eq!(paren_group_end(b"(a\nb", 0, 3), None);
    assert_eq!(paren_group_end(b"x()", 0, 3), None);
}
