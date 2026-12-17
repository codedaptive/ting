// codechi:test zut
use super::PoolFailed;

#[test]
fn zut_display_includes_failure_reason() {
    assert!(PoolFailed { reason: "reader vanished".into() }.to_string().contains("reader vanished"));
}
