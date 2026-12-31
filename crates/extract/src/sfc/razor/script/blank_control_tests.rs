// codechi:test zut
//! Fork `blankControl` cases.
use super::blank_control::blank_control;

#[test]
fn consumes_else_and_keeps_emitted_text() {
    let s = "@if (a) { <text>yes();</text> } else { <text>no();</text> } after();";
    let mut out: Vec<u16> = s.encode_utf16().collect();
    let end = blank_control(s.as_bytes(), &mut out, 0, s.len());
    assert_eq!(end, s.find(" after").unwrap());
    assert_eq!(
        String::from_utf16(&out)
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
        "yes(); no(); after();"
    );
}
#[test]
fn unclosed_control_blanks_until_limit() {
    let s = "@if (a";
    let mut out: Vec<u16> = s.encode_utf16().collect();
    assert_eq!(blank_control(s.as_bytes(), &mut out, 0, s.len()), s.len());
    assert!(out.iter().all(|c| *c == 32));
}
