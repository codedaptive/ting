// codechi:test zut
use super::blank_spans;

#[test]
fn blanks_each_span_and_keeps_line_endings() {
    let units: Vec<u16> = "AB(x\r\ny) cd".encode_utf16().collect();
    let out = blank_spans(&units, &[(0, 8)]);
    assert_eq!(String::from_utf16_lossy(&out), "    \r\n   cd");
    assert_eq!(blank_spans(&units, &[]), units);
}
