// codechi:test rit
use super::staging_name;
use store::location::DATABASE_FILENAME;

#[test]
fn staging_name_contains_the_pid_and_tag() {
    assert_eq!(staging_name(1234, "a0ef"), format!("{DATABASE_FILENAME}.seed-1234-a0ef.tmp"));
    assert_eq!(staging_name(0, "0"), format!("{DATABASE_FILENAME}.seed-0-0.tmp"));
}
