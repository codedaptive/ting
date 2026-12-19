// codechi:test zut
use super::claim_moving::claim_moving;
use ::index::overlay::{ClaimedBase, OverlayError};

#[test]
fn base_moving_waits_only_for_an_unsettled_revision_or_a_job_under_way() {
    let claim = |job_under_way| Ok(ClaimedBase { pin: 3, chain: "3".into(), commit: "abc".into(), job_under_way });
    for (name, result, wait) in [
        ("moving", Err(OverlayError::BaseMoving), true),
        ("under way", claim(true), true),
        ("settled", claim(false), false),
        ("missing revision", Err(OverlayError::NoRevision), false),
    ] {
        assert_eq!(claim_moving(result), wait, "{name}");
    }
}
