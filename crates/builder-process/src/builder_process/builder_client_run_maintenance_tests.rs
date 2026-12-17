// codechi:test rit
use super::builder_client_test_support::script;
use super::BuilderClient;
use ::builder::MaintenanceReport;
use ::builder::MaintenanceStep;
use ::builder::StepOutcome;
use ::watch_sync::WatchSyncError;

/// The failure a builder answers any first request other than `runMaintenance` with.
const NOT_MAINTENANCE: &str = "not a runMaintenance request";

/// A builder answering its first request with `answer` when that request is `runMaintenance` with id 1, and with a
/// `NOT_MAINTENANCE` failure otherwise.
fn answering(answer: &str) -> BuilderClient {
    let body = format!(
        r#"printf '{{"op":"ready","pid":1}}\n'; read -r line
case "$line" in
  *'"op":"runMaintenance"'*'"id":1'*|*'"id":1'*'"op":"runMaintenance"'*) printf '%s\n' '{answer}';;
  *) printf '{{"id":1,"ok":false,"error":"{NOT_MAINTENANCE}","errorName":"Error"}}\n';;
esac
read -r line"#
    );
    BuilderClient::start(script(&body).0)
}

fn report() -> MaintenanceReport {
    let step = |name: &str, root: Option<&str>, outcome| MaintenanceStep {
        step: name.into(),
        root: root.map(str::to_string),
        outcome,
    };
    MaintenanceReport {
        steps: vec![
            step("maintain-clean-up", None, StepOutcome::Done("removed 0 finished rows".into())),
            step("maintain-truncate-wal", Some("/x/r"), StepOutcome::NotAvailable("no store seam".into())),
            step("maintain-remove-gone", None, StepOutcome::NotAvailable("not ported".into())),
            step("maintain-pins", None, StepOutcome::NotAvailable("not ported".into())),
        ],
    }
}

mod integration {
    use super::*;

    #[test]
    fn run_maintenance_sends_the_request_and_returns_the_report() {
        let answer = format!(r#"{{"id":1,"ok":true,"result":{}}}"#, serde_json::to_string(&report()).unwrap());
        assert_eq!(answering(&answer).run_maintenance(), Ok(report()));
    }

    #[test]
    fn a_maintenance_reply_without_a_report_is_a_failure() {
        for answer in [r#"{"id":1,"ok":true}"#, r#"{"id":1,"ok":true,"result":{"removed":0}}"#] {
            assert_eq!(
                answering(answer).run_maintenance(),
                Err(WatchSyncError::Failed("the index builder's maintenance reply has no report".into())),
                "{answer}"
            );
        }
    }
}
