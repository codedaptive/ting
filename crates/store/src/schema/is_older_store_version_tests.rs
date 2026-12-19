// codechi:test zut
use super::is_older_store_version::is_older_store_version;

#[test]
fn zut_is_older_store_version() {
    let mut failures = Vec::new();
    for (version, expected) in [(0, false), (1, true), (9, true), (10, true), (11, true), (12, false), (13, false)] {
        let actual = is_older_store_version(version);
        if actual != expected {
            failures.push((version, expected, actual));
        }
    }
    assert!(failures.is_empty(), "(version, expected, actual): {failures:?}");
}
