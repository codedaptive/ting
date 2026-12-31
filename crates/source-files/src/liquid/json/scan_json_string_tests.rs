// codechi:test zut
use super::scan_json_string;

fn u(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn scan(s: &str) -> Option<(String, usize)> {
    scan_json_string(&u(s), 0).map(|(v, end)| (String::from_utf16_lossy(&v), end))
}

#[test]
fn reads_up_to_the_closing_quote() {
    assert_eq!(scan(r#""main-product", 1"#), Some(("main-product".into(), 14)));
    assert_eq!(scan(r#""""#), Some((String::new(), 2)));
    assert_eq!(scan("\"\u{e9}\u{1F600}\"x"), Some(("\u{e9}\u{1F600}".into(), 5)));
}

#[test]
fn decodes_every_escape() {
    assert_eq!(scan(r#""\"\\\/\b\f\n\r\t""#).map(|r| r.0), Some("\"\\/\u{8}\u{c}\n\r\t".into()));
    assert_eq!(scan(r#""Aé""#).map(|r| r.0), Some("A\u{e9}".into()));
    assert_eq!(scan(r#""😀""#).map(|r| r.0), Some("\u{1F600}".into()));
}

#[test]
fn keeps_a_lone_surrogate_escape_as_its_unit() {
    let (units, _) = scan_json_string(&u(r#""a\ud800""#), 0).unwrap();
    assert_eq!(units, [0x61, 0xD800]);
}

#[test]
fn rejects_what_both_readers_reject() {
    assert_eq!(scan(r#""open"#), None);
    assert_eq!(scan(r#""bad \x""#), None);
    assert_eq!(scan(r#""\'""#), None);
    assert_eq!(scan(r#""\u12""#), None);
    assert_eq!(scan(r#""\u12g4""#), None);
    assert_eq!(scan("\"two\nlines\""), None);
    assert_eq!(scan("\"cr\r\""), None);
    assert_eq!(scan("\"tab\t\""), None);
    assert_eq!(scan("\"nul\u{0}\""), None);
    assert_eq!(scan("\"ends in a backslash\\"), None);
}
