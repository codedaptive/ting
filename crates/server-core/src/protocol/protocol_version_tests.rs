// codechi:test zut
use super::PROTOCOL_VERSION;

#[test]
fn is_the_version_the_fork_claims() {
    assert_eq!(PROTOCOL_VERSION, "2024-11-05");
}
