// codechi:test zit
use super::explore_diagnostics_tests::diag;
use serde_json::json;

#[test]
fn fractional_limits_are_preserved_in_diagnostic_json() {
    let mut diagnostic = diag();
    for raw in [2.5, 1.5] {
        diagnostic.set_max_files(raw);
        let report = diagnostic.build_report("", 0, 13000, 0);
        assert_eq!(report["budget"]["maxFiles"], json!(raw));
        assert_eq!(report["budget"]["maxFiles"].to_string(), raw.to_string());
    }
}

#[test]
fn start_and_whole_number_updates_keep_integer_json_numbers() {
    let mut diagnostic = diag();
    let initial = diagnostic.build_report("", 0, 13000, 0);
    assert_eq!(initial["budget"]["maxFiles"].as_u64(), Some(4));
    assert_eq!(initial["budget"]["maxFiles"].to_string(), "4");
    for (raw, expected) in [(4.0, 4), (2.0, 2), (1.0, 1)] {
        diagnostic.set_max_files(raw);
        let report = diagnostic.build_report("", 0, 13000, 0);
        assert_eq!(report["budget"]["maxFiles"].as_u64(), Some(expected));
        assert_eq!(
            report["budget"]["maxFiles"].to_string(),
            expected.to_string()
        );
    }
}

#[test]
fn invalid_limits_leave_the_last_valid_observation_unchanged() {
    let mut diagnostic = diag();
    diagnostic.set_max_files(2.5);
    for raw in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, 0.0] {
        diagnostic.set_max_files(raw);
        assert_eq!(
            diagnostic.build_report("", 0, 13000, 0)["budget"]["maxFiles"],
            json!(2.5)
        );
    }
}
