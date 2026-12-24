// codechi:test zut
use super::seed_staging_name;

#[test]
fn seed_staging_name_cases() {
    for (pid, tag, expected) in [
        (1234, "a0ef", "ccting.db.seed-1234-a0ef.tmp"),
        (0, "0", "ccting.db.seed-0-0.tmp"),
        (u32::MAX, "ab12cd34", "ccting.db.seed-4294967295-ab12cd34.tmp"),
    ] {
        assert_eq!(seed_staging_name(pid, tag), expected);
    }
}
