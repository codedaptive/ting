// codechi:test zit
use std::collections::HashMap;

use super::builder_test_support::idle_shared;
use super::detach_progress_request::detach_progress_request;

#[test]
fn a_request_leaves_its_jobs_list_and_the_last_one_takes_the_entry_with_it() {
    // (row, the requests of job-1 before, the job detached from, the request detached, job-1's requests after)
    let rows: [(&str, &[u64], &str, u64, Option<&[u64]>); 5] = [
        ("one of three", &[7, 8, 9], "job-1", 8, Some(&[7, 9])),
        ("the first", &[7, 8], "job-1", 7, Some(&[8])),
        ("the last one", &[7], "job-1", 7, None),
        ("a request not attached", &[7], "job-1", 5, Some(&[7])),
        ("another job", &[7], "job-2", 7, Some(&[7])),
    ];
    for (row, before, job, request, after) in rows {
        let (shared, _) = idle_shared(&format!("detach-progress-{}", row.replace(' ', "-")));
        let mut state = shared.lock();
        state.progress_requests = HashMap::from([("job-1".to_string(), before.to_vec())]);
        detach_progress_request(&mut state, job, request);
        assert_eq!(state.progress_requests.get("job-1").map(Vec::as_slice), after, "{row}");
        assert_eq!(state.progress_requests.len(), usize::from(after.is_some()), "{row}: no other entry");
    }
}
