// codechi:test zut
use super::rebuild_grace::rebuild_grace;

#[test]
fn rebuild_grace_rows() {
    for (case, rebuilt_at, now, grace, expected) in [
        ("inside the grace", Some(1000), 1500, 1000, Some(2000)),
        ("at its end", Some(1000), 2000, 1000, None),
        ("past its end", Some(1000), 2500, 1000, None),
        ("no rebuild", None, 1500, 1000, None),
        ("saturating", Some(i64::MAX - 10), 1500, 1000, Some(i64::MAX)),
        ("saturated at its end", Some(i64::MAX - 10), i64::MAX, 1000, None),
    ] {
        assert_eq!(rebuild_grace(rebuilt_at, now, grace), expected, "{case}");
    }
}
