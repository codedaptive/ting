// codechi:test zut
use super::cold_hold::cold_hold;

#[test]
fn zut_cold_hold() {
    for (label, eligible, bytes, available, expected) in [
        ("not eligible", false, None, 589_842, false),
        ("at share boundary", true, Some(1), 589_842, true),
        ("one byte over share", true, Some(1), 589_841, false),
        ("no memory", true, Some(0), 0, false),
    ] {
        let held = cold_hold(eligible, 1, || bytes.expect(label), available);
        assert_eq!(held, expected, "{label}");
    }
}
