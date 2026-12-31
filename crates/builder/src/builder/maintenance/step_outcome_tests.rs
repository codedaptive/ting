// codechi:test zut
use super::StepOutcome;

#[test]
fn each_outcome_round_trips_through_its_wire_json() {
    for outcome in [
        StepOutcome::Done("removed 0 finished rows".into()),
        StepOutcome::Failed("acme: git unavailable".into()),
        StepOutcome::NotAvailable("not ported".into()),
    ] {
        let line = serde_json::to_string(&outcome).unwrap();
        assert_eq!(serde_json::from_str::<StepOutcome>(&line).unwrap(), outcome, "{line}");
    }
}

#[test]
fn the_variant_names_are_camel_case_on_the_wire() {
    for (outcome, name) in [
        (StepOutcome::Done("d".into()), "\"done\""),
        (StepOutcome::Failed("f".into()), "\"failed\""),
        (StepOutcome::NotAvailable("n".into()), "\"notAvailable\""),
    ] {
        let line = serde_json::to_string(&outcome).unwrap();
        assert!(line.contains(name), "{line} names {name}");
    }
}
