// codechi:test zut
use super::StopOutcome;

#[test]
fn the_outcomes_are_distinct() {
    assert_ne!(StopOutcome::Stopped, StopOutcome::NotRunning);
    assert_ne!(StopOutcome::Kept, StopOutcome::Unverified);
    assert_ne!(StopOutcome::StillRunning, StopOutcome::Stopped);
}
