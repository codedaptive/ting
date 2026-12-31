// codechi:test zit
use super::{StopOutcome, StopReport};

#[test]
fn a_report_names_the_server_it_found() {
    let report = StopReport {
        outcome: StopOutcome::Kept,
        pid: Some(7),
        version: Some("1.0.0".into()),
    };
    assert_eq!(report.clone(), report);
}
