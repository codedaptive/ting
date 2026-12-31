// codechi:test zut
use super::ReleaseOutcome;

#[test]
fn the_outcomes_are_distinct() {
    assert_ne!(ReleaseOutcome::Released, ReleaseOutcome::NoServer);
    assert_ne!(ReleaseOutcome::Failed, ReleaseOutcome::NoServer);
}
