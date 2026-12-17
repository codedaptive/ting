// codechi:test zut
use super::is_older_release;

#[test]
fn only_a_plain_release_strictly_older_is_older() {
    assert!(is_older_release("1.2.3", "1.2.4"));
    assert!(is_older_release("1.9.9", "2.0.0"));
    assert!(is_older_release("0.10.0", "0.11.0"));
    assert!(!is_older_release("1.2.3", "1.2.3"));
    assert!(!is_older_release("1.3.0", "1.2.9"));
    // A prerelease, a build suffix or an unknown version is never older, on either side.
    assert!(!is_older_release("1.2.3-beta", "2.0.0"));
    assert!(!is_older_release("1.2.3", "2.0.0+build"));
    assert!(!is_older_release("0.0.0-unknown", "1.0.0"));
    assert!(!is_older_release("1.2", "1.3.0"));
}
