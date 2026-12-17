// codechi:test zut
use super::SYNTHESIS_PENDING_KEY;

#[test]
fn synthesis_wiring_pending_key_matches_persisted_metadata_name() {
    assert_eq!(SYNTHESIS_PENDING_KEY, "synthesis_pending");
}
