// codechi:test zut
//! `TruncateOutcome`: two plain values that compare by variant and copy.

use super::truncate_outcome::TruncateOutcome;

#[test]
fn outcomes_compare_by_variant() {
    assert_eq!(TruncateOutcome::Checkpointed, TruncateOutcome::Checkpointed);
    assert_eq!(TruncateOutcome::Refused, TruncateOutcome::Refused);
    assert_ne!(TruncateOutcome::Checkpointed, TruncateOutcome::Refused);
}

#[test]
fn an_outcome_copies() {
    let outcome = TruncateOutcome::Refused;
    let copy = outcome;
    assert_eq!(outcome, copy);
    assert_eq!(format!("{outcome:?}"), "Refused");
}
