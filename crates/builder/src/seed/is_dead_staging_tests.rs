// codechi:test rit
use super::is_dead_staging;
use store::location::DATABASE_FILENAME;

#[test]
fn only_another_dead_nonzero_staging_pid_is_dead() {
    let alive = |pid| pid == 42;
    let staged = |rest: &str| format!("{DATABASE_FILENAME}.seed-{rest}");
    assert!(is_dead_staging(&staged("23-ab.tmp"), 7, &alive));
    assert!(!is_dead_staging(&staged("42-ab.tmp"), 7, &alive));
    assert!(!is_dead_staging(&staged("7-ab.tmp"), 7, &alive));
    assert!(!is_dead_staging(&staged("0-ab.tmp"), 7, &alive));
    assert!(!is_dead_staging("unrelated-23-ab.tmp", 7, &alive));
    assert!(is_dead_staging(&staged("23-ab.tmp-wal"), 7, &alive));
}
