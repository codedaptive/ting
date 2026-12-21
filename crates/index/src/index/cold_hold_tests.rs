// codechi:test zut
use super::cold_hold::cold_hold;

#[test]
fn zut_cold_hold() {
    for (label, eligible, bytes, available, expected) in [
        ("not eligible", false, None, 589_842, false),
        ("at available boundary", true, Some(1), 196_614, true),
        ("one byte over available", true, Some(1), 196_613, false),
        ("no memory", true, Some(0), 0, false),
    ] {
        let held = cold_hold(eligible, 1, || bytes.expect(label), available, None);
        assert_eq!(held, expected, "{label}");
    }
}
