// codechi:test zut
//! Fork `blankRazor` cases.
use super::blank_razor::blank_razor;

#[test]
fn bounds_scan_and_keeps_email() {
    let s = "me@example.com @Name; @Later";
    let mut out: Vec<u16> = s.encode_utf16().collect();
    blank_razor(s.as_bytes(), &mut out, 0, s.find(';').unwrap());
    assert_eq!(
        String::from_utf16(&out).unwrap(),
        "me@example.com 0    ; @Later"
    );
}
#[test]
fn explicit_expression_past_limit_stops_scan() {
    let s = "@(a) @Name";
    let mut out: Vec<u16> = s.encode_utf16().collect();
    blank_razor(s.as_bytes(), &mut out, 0, 3);
    assert_eq!(String::from_utf16(&out).unwrap(), s);
}
