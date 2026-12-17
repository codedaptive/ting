// codechi:test rit
use super::step_outcome_of::step_outcome_of;
use super::StepOutcome;
use ::store::TruncateOutcome;

#[test]
fn checkpointed_maps_to_done() {
    assert_eq!(
        step_outcome_of(TruncateOutcome::Checkpointed),
        StepOutcome::Done("TRUNCATE checkpoint ran".into())
    );
}

#[test]
fn refused_maps_to_failed() {
    assert_eq!(
        step_outcome_of(TruncateOutcome::Refused),
        StepOutcome::Failed("the store refused the TRUNCATE checkpoint; the next window retries".into())
    );
}
