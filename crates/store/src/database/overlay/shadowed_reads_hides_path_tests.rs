// codechi:test zit
use super::shadowed_reads_fixture_tests::shadow;

#[test]
fn hides_only_shadowed_paths() {
    let shadow = shadow();
    assert!(shadow.hides_path("gone.ts"));
    assert!(!shadow.hides_path("kept.ts"));
    assert!(!shadow.hides_path("x.ts"));
}
