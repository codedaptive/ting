// codechi:test zit
use super::{MaintenanceReport, MaintenanceStep, StepOutcome};

#[test]
fn a_report_round_trips_with_its_steps_in_order() {
    let step = |name: &str, root: Option<&str>, outcome| MaintenanceStep {
        step: name.into(),
        root: root.map(str::to_string),
        outcome,
    };
    let report = MaintenanceReport {
        steps: vec![
            step("maintain-clean-up", None, StepOutcome::Done("removed 0 finished rows".into())),
            step("maintain-truncate-wal", Some("/x/r"), StepOutcome::NotAvailable("no seam".into())),
            step("maintain-remove-gone", None, StepOutcome::NotAvailable("not ported".into())),
            step("maintain-pins", None, StepOutcome::NotAvailable("not ported".into())),
        ],
    };
    let value = serde_json::to_value(&report).unwrap();
    let names: Vec<&str> = value["steps"].as_array().unwrap().iter().map(|s| s["step"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        ["maintain-clean-up", "maintain-truncate-wal", "maintain-remove-gone", "maintain-pins"]
    );
    assert_eq!(serde_json::from_value::<MaintenanceReport>(value).unwrap(), report);
}
