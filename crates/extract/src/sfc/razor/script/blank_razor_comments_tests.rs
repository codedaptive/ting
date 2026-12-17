// codechi:test zut
//! Fork `blankRazorComments` cases.

use super::blank_razor_comments::blank_razor_comments;

#[test]
fn comments_are_blank_with_offsets_kept() {
    let source = "a @* <script>x();</script> *@ b";
    let units: Vec<u16> = source.encode_utf16().collect();
    let out = blank_razor_comments(&units);
    assert_eq!(out.len(), units.len());
    let text = String::from_utf16(&out).unwrap();
    assert!(!text.contains("script"));
    assert_eq!(text.find('b'), source.find(" b").map(|i| i + 1));
}

#[test]
fn unterminated_comment_stops_without_blanking() {
    let units: Vec<u16> = "x @* open\r\ny".encode_utf16().collect();
    assert_eq!(blank_razor_comments(&units), units);
}
