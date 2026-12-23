// codechi:test zut
use super::worker_job_tests::job;
use super::WorkerRequest;

#[test]
fn request_lines() {
    let rows = [
        (WorkerRequest::Run { job: job() }, r#"{"type":"run","job":{"kind":"coldBuild","id":"j","root":"repo","folder":"data","dbPath":"db","busyTimeoutMs":30000}}"#),
        (WorkerRequest::Stop, r#"{"type":"stop"}"#),
        (WorkerRequest::Fit { fits: false }, r#"{"type":"fit","fits":false}"#),
    ];
    for (request, line) in rows {
        assert_eq!(serde_json::to_string(&request).unwrap(), line);
        assert_eq!(serde_json::from_str::<WorkerRequest>(line).unwrap(), request);
    }
    assert!(serde_json::from_str::<WorkerRequest>(r#"{"type":"unknown"}"#).is_err());
}
