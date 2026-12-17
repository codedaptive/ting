// codechi:test zit
use super::SubprojectScanOptions;

#[test]
fn zut_defaults_match_the_fork() {
    let options = SubprojectScanOptions::default();
    assert_eq!(options.max_depth, 4);
    assert_eq!(options.max, 64);
}
