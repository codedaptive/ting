// codechi:test zit
use super::{MaintenanceStep, StepOutcome};

#[test]
fn a_step_with_and_without_a_root_round_trips_by_its_field_names() {
    for root in [None, Some("/x/r".to_string())] {
        let step = MaintenanceStep {
            step: "maintain-truncate-wal".into(),
            root,
            outcome: StepOutcome::NotAvailable("no seam".into()),
        };
        let value = serde_json::to_value(&step).unwrap();
        assert_eq!(value["step"], "maintain-truncate-wal", "{value}");
        assert!(value.get("outcome").is_some(), "{value}");
        assert_eq!(serde_json::from_value::<MaintenanceStep>(value).unwrap(), step);
    }
}
