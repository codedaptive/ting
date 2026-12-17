// codechi:test rit
//! Where a member scan starts (fork name-matcher.ts:8514-8518: `let state = 'body'`).

use super::objc_scan_state::ObjcScanState;

#[test]
fn zut_a_scan_starts_past_any_head_and_ivar_block() {
    assert_eq!(ObjcScanState::default(), ObjcScanState::Body);
}
