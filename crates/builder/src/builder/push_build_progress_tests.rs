// codechi:test rit
use std::collections::HashMap;

use super::builder_test_support::idle_shared;
use super::push_build_progress::push_build_progress;
use super::{BuildProgress, BuilderPush, BuilderToServer};
use ::index::{IndexPhase, IndexProgress};

#[test]
fn a_report_goes_to_each_attached_request_in_attach_order_and_nowhere_without_one() {
    let report = IndexProgress { phase: IndexPhase::Parsing, current: 12, total: 40, current_file: Some("src/a.rs".into()) };
    let pushed = |request: u64| {
        BuilderToServer::Push(BuilderPush::Progress {
            request,
            progress: BuildProgress {
                phase: IndexPhase::Parsing,
                current: 12,
                total: 40,
                current_file: Some("src/a.rs".into()),
            },
        })
    };
    // (row, the job pushed for, the messages sent); job-1 has requests 9 then 7 attached.
    let rows = [
        ("attached", "job-1", vec![pushed(9), pushed(7)]),
        ("nothing attached", "job-2", vec![]),
    ];
    for (row, job, sent) in rows {
        let (shared, recorded) = idle_shared(&format!("push-build-progress-{}", row.replace(' ', "-")));
        shared.lock().progress_requests = HashMap::from([("job-1".to_string(), vec![9, 7])]);
        push_build_progress(&shared, job, &report);
        assert_eq!(recorded.sent.all(), sent, "{row}");
    }
}
