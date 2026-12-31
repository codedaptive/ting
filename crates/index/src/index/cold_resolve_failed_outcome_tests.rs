// codechi:test zut
use super::cold_resolve_failed_outcome::cold_resolve_failed_outcome;
use super::ResolutionOutcome;
use ::resolve::store_driver::ColdResolveFailed;

#[test]
fn zut_cold_resolve_failed_outcome() {
    for (label, reason, expected) in [
        ("worker panic", "worker 3 panicked: boom", "cold resolve failed: worker 3 panicked: boom"),
        ("empty reason", "", "cold resolve failed: "),
    ] {
        let failed = ColdResolveFailed { reason: reason.to_string() };
        assert_eq!(
            cold_resolve_failed_outcome(&failed),
            ResolutionOutcome::Failed { error: expected.to_string() },
            "{label}"
        );
    }
}
