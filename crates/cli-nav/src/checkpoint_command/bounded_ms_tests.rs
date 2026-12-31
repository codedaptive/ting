// codechi:test zut
use super::bounded_ms::bounded_ms;

#[test]
fn zut_bounded_ms_takes_trimmed_digits_up_to_the_ceiling_else_the_default() {
    let rows: [(Option<&str>, u64); 13] = [
        (None, 7),
        (Some(""), 7),
        (Some("   "), 7),
        (Some("-1"), 7),
        (Some("1.5"), 7),
        (Some("abc"), 7),
        (Some("+5"), 7),
        (Some("1 2"), 7),
        (Some(" 42 "), 42),
        (Some("0"), 0),
        (Some("100"), 100),
        (Some("101"), 100),
        (Some("18446744073709551616"), 100),
    ];
    for (raw, expected) in rows {
        assert_eq!(bounded_ms(raw, 7, 100), expected, "{raw:?}");
    }
}
