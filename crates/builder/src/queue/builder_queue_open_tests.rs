// codechi:test rit
use std::time::{Duration, Instant};

use queuekit::{wall_now_secs, DrainLease, QueueBackend};

use super::builder_stream::builder_stream;
use super::queue_test_support::{open_queue, TestClock};
use super::{BuilderQueue, BuilderQueueError, JobKind, QueueClock, BUILDER_QUEUE_FILENAME};
use ::repo_state::git::temp_dir;
use ::repo_state::git::test_dir::TestDir;

fn dir_with_foreign_lease(name: &str, age_secs: f64) -> TestDir {
    let dir = temp_dir(&format!("queue-{name}"));
    let foreign = DrainLease::with_ttl(&dir, &builder_stream().0, "dead-builder".into(), 15.0);
    assert!(foreign.try_acquire(wall_now_secs() - age_secs));
    dir
}

#[test]
fn opens_the_queue_file_in_the_state_dir_with_the_lease_beside_it() {
    let (dir, _clock, queue) = open_queue("open-files");
    assert_eq!(BUILDER_QUEUE_FILENAME, "ccting-builder-queue.db");
    assert!(dir.join(BUILDER_QUEUE_FILENAME).is_file());
    assert!(dir.join(format!("{}.drain.lease", builder_stream().0)).is_file());
    assert!(queue.state().running.is_empty());
    assert!(queue.state().waiting.is_empty());
    drop(queue);
    assert!(!dir.join(format!("{}.drain.lease", builder_stream().0)).exists(), "dropping the queue lets the lease go");
}

#[test]
fn a_second_builder_is_refused_while_the_first_holds_the_queue() {
    let (dir, clock, first) = open_queue("open-busy");
    let refused = BuilderQueue::open(&dir, clock.clone()).err();
    assert_eq!(refused, Some(BuilderQueueError::Busy { path: dir.join(BUILDER_QUEUE_FILENAME) }));
    drop(first);
    BuilderQueue::open(&dir, clock).unwrap();
}

#[test]
fn a_dead_builders_lease_is_taken_once_its_heartbeat_is_older_than_the_3_s_ttl() {
    let dir = dir_with_foreign_lease("open-stale-lease", 3.5);
    let opened = BuilderQueue::open(&dir, TestClock::at(1_000));
    assert!(opened.is_ok(), "a 3.5 s old heartbeat is past the 3 s TTL: {:?}", opened.err());
}

#[test]
fn a_live_builders_lease_inside_the_3_s_ttl_refuses_the_open() {
    let dir = dir_with_foreign_lease("open-live-lease", 2.0);
    let refused = BuilderQueue::open(&dir, TestClock::at(1_000)).err();
    assert_eq!(refused, Some(BuilderQueueError::Busy { path: dir.join(BUILDER_QUEUE_FILENAME) }));
}

#[test]
fn a_second_open_in_the_same_process_is_refused_even_when_the_lease_file_looks_stale() {
    let (dir, clock, first) = open_queue("open-guard");
    DrainLease::with_ttl(&dir, &builder_stream().0, "other-builder".into(), 15.0).heartbeat(wall_now_secs() - 60.0);
    let refused = BuilderQueue::open(&dir, clock.clone()).err();
    assert_eq!(refused, Some(BuilderQueueError::Busy { path: dir.join(BUILDER_QUEUE_FILENAME) }));
    drop(first);
    BuilderQueue::open(&dir, clock).unwrap();
}

#[test]
fn reopening_puts_back_the_jobs_a_builder_left_claimed_and_keeps_finished_ones_without_running_them_again() {
    let (dir, clock, mut first) = open_queue("open-reclaim");
    let done = first.enqueue(JobKind::Sync, "/done", None, &[]).unwrap();
    let running = first.enqueue(JobKind::ColdBuild, "/running", None, &[]).unwrap();
    let waiting = first.enqueue(JobKind::ColdBuild, "/waiting", None, &[]).unwrap();
    assert_eq!(first.lease_next().unwrap().id, done);
    first.complete(&done).unwrap();
    assert_eq!(first.lease_next().unwrap().id, running);
    drop(first);

    let mut second = BuilderQueue::open(&dir, TestClock::at(clock.now_ms())).unwrap();
    let kept: Vec<String> = second.kit.backend().completed(None).unwrap().into_iter().map(|job| job.id.0).collect();
    assert_eq!(kept, [done], "the finished row stays in the queue file");
    let ids: Vec<String> = second.state().waiting.into_iter().map(|job| job.id).collect();
    assert_eq!(ids, [running.clone(), waiting.clone()], "both wait again, in the order written");
    let mut ran = Vec::new();
    while let Some(job) = second.lease_next() {
        second.complete(&job.id).unwrap();
        ran.push(job.id);
    }
    assert_eq!(ran, [running, waiting], "the finished job is never returned again");
}

#[test]
fn reopening_reports_only_the_leased_job_and_requeues_both() {
    use ::host_lock::fault_log::{Fault, FaultReason};

    let (dir, clock, mut first) = open_queue("open-orphans");
    clock.set(500);
    let leased = first.enqueue(JobKind::Sync, "/leased", None, &[]).unwrap();
    let waiting = first.enqueue(JobKind::Sync, "/waiting", None, &[]).unwrap();
    clock.set(1_000);
    assert_eq!(first.lease_next().unwrap().id, leased);
    drop(first);

    let mut second = BuilderQueue::open(&dir, TestClock::at(181_000)).unwrap();
    assert_eq!(second.take_orphans(), [Fault {
        reason: FaultReason::DeadProcess,
        folder: "/leased".into(),
        lost: Duration::from_secs(180),
    }]);
    let ids: Vec<_> = second.state().waiting.into_iter().map(|job| job.id).collect();
    assert_eq!(ids, [leased, waiting]);
}

mod integration {
    use super::*;

    #[test]
    fn the_held_lease_is_kept_fresh_by_a_heartbeat() {
        let (dir, _clock, _queue) = open_queue("open-heartbeat");
        let t0 = wall_now_secs();
        let probe = DrainLease::with_ttl(&dir, &builder_stream().0, "probe".into(), 0.0);
        let guard = Instant::now() + Duration::from_secs(20);
        while !probe.is_held_by_other(t0 + 0.5) {
            assert!(Instant::now() < guard, "no heartbeat written after t0 + 0.5 s within 20 s");
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}
