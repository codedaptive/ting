// codechi:test zit
use super::queue_test_support::open_queue;
use super::JobKind;

#[test]
fn one_job_at_a_time_and_a_sync_queued_behind_a_running_cold_build_goes_before_the_next() {
    let (_dir, _clock, mut queue) = open_queue("lease-order");
    assert!(queue.lease().is_none(), "nothing waits");
    let x = queue.enqueue(JobKind::ColdBuild, "/x", None, &[]).unwrap();
    assert_eq!(queue.lease().unwrap().id, x);
    let y = queue.enqueue(JobKind::ColdBuild, "/y", None, &[]).unwrap();
    let z = queue.enqueue(JobKind::Sync, "/z", None, &[]).unwrap();
    assert!(queue.lease().is_none(), "the running cold build is never preempted");
    queue.complete(&x).unwrap();
    assert_eq!(queue.lease().unwrap().id, z, "the sync goes ahead of the cold build queued first");
    queue.complete(&z).unwrap();
    assert_eq!(queue.lease().unwrap().id, y);
}

#[test]
fn lease_claims_a_written_job_after_its_initial_claim_failed() {
    let (_dir, _clock, mut queue) = open_queue("lease-unclaimed");
    queue.fail_submit_at = Some(queue.submits + 1);
    assert!(queue.enqueue(JobKind::Open, "/unclaimed", None, &[]).is_err());
    let leased = queue.lease();
    assert_eq!(leased.as_ref().map(|job| (job.kind, job.root.as_str())), Some((JobKind::Open, "/unclaimed")));
}

#[test]
fn one_projects_jobs_never_run_together() {
    let (_dir, _clock, mut queue) = open_queue("lease-project");
    let open = queue.enqueue(JobKind::Open, "/p", None, &[]).unwrap();
    queue.enqueue(JobKind::CatchUp, "/p", None, &[]).unwrap();
    assert_eq!(queue.lease().unwrap().id, open);
    assert!(queue.lease().is_none());
    assert_eq!(queue.state().running.unwrap().id, open);
}

#[test]
fn a_retry_waits_out_its_backoff_on_the_queue_clock() {
    let (_dir, clock, mut queue) = open_queue("lease-backoff");
    let catch_up = queue.enqueue(JobKind::CatchUp, "/p", None, &[]).unwrap();
    queue.lease().unwrap();
    let locked = ::watch_sync::WatchSyncError::LockUnavailable("held".into());
    let retry = queue.fail(&catch_up, &locked).unwrap().unwrap();
    assert!(queue.lease().is_none(), "1 s of backoff from 1000 ms");
    clock.set(1_999);
    assert!(queue.lease().is_none());
    clock.set(2_000);
    assert_eq!(queue.lease().unwrap().id, retry);
}
