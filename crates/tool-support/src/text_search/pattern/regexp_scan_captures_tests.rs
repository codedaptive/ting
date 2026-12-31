// codechi:test zut
use super::regexp_scan_captures::regexp_scan_captures;

#[test]
fn counts_captures_but_not_classes_escapes_or_lookbehind() {
    let input: Vec<u16> = r"(a)[(]\((?<name>x)(?<=y)".encode_utf16().collect();
    assert_eq!(regexp_scan_captures(&input), (2, true));
}
