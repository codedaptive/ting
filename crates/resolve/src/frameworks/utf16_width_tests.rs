// codechi:test zut
use super::utf16_width::utf16_width;

// Fork express.ts:223,261 and java.ts:267,369,473,504: JavaScript string lengths are UTF-16 units.
#[test]
fn zut_width_counts_utf16_units_of_the_span() {
    let text = "a🙂é,";
    assert_eq!(utf16_width(text, 0..1), 1);
    assert_eq!(utf16_width(text, 0..5), 3);
    assert_eq!(utf16_width(text, 0..8), 5);
    assert_eq!(utf16_width(text, 1..3), 0, "not a character boundary");
    assert_eq!(utf16_width(text, 0..99), 0, "past the end");
}
