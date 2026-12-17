// codechi:test zit
use super::measurement_phase::MeasurementPhase;
use super::measurement_stop::MeasurementStop;
use super::measurement_test_support::{HeldCaller, LIMIT, LONG};

#[test]
fn held_caller_releases_the_hook_and_receives_the_answer_with_either_hang_guard() {
    for bound in [None, Some(LONG + LIMIT)] {
        let mut held = HeldCaller::start(MeasurementPhase::Reader, |hook| {
            hook(MeasurementPhase::Reader, &MeasurementStop::default());
            7
        });
        held.wait_reached();
        assert_eq!(
            match bound {
                None => held.finish(),
                Some(bound) => held.finish_within(bound),
            },
            7
        );
    }
}
