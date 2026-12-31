// codechi:test zit
use super::{format_job_line, JobEvent};
use crate::JobKind;

fn end(error: Option<&str>) -> JobEvent {
    JobEvent::End { kind: JobKind::WatchSync, root: "/p".into(), error: error.map(str::to_string) }
}

#[test]
fn start_and_end_lines_are_the_forks() {
    let fault = JobEvent::Fault { kind: JobKind::Sync, root: "/p".into(), message: "pid 12\n stuck".into() };
    assert_eq!(format_job_line(&fault, 0), "1970-01-01T00:00:00.000Z tool fault sync /p: pid 12 stuck");
    let start = JobEvent::Start { kind: JobKind::ColdBuild, root: "/repo".into() };
    assert_eq!(format_job_line(&start, 1_793_491_200_123), "2026-11-01T00:00:00.123Z job start cold-build /repo");
    assert_eq!(format_job_line(&end(None), 0), "1970-01-01T00:00:00.000Z job end watch-sync /p ok");
    assert_eq!(
        format_job_line(&end(Some("database is locked")), 951_782_400_000),
        "2000-02-29T00:00:00.000Z job end watch-sync /p failed: database is locked"
    );
    assert!(format_job_line(&end(None), 4_102_444_799_999).starts_with("2099-12-31T23:59:59.999Z "));
}

#[test]
fn a_failure_is_one_bounded_line() {
    let line = format_job_line(&end(Some("first\n\n  second\tthird ")), 0);
    assert!(line.ends_with("failed: first second third"), "{line}");
    let long = "x".repeat(400);
    let line = format_job_line(&end(Some(&long)), 0);
    assert!(line.ends_with(&format!("failed: {}...", "x".repeat(300))), "{line}");
    assert!(format_job_line(&end(Some(" \n")), 0).ends_with(" /p failed: "), "an empty message stays empty");
}

#[test]
fn a_call_wait_is_one_unstamped_line() {
    for (queued, job, line) in [
        (true, Some("j-7"), "call-wait call=- folder=/repo cause=graph-queued job=j-7 waited_ms=42"),
        (false, None, "call-wait call=- folder=/repo cause=graph-blocked job=- waited_ms=42"),
    ] {
        let event = JobEvent::CallWait { root: "/repo".into(), queued, job: job.map(str::to_string), waited_ms: 42 };
        assert_eq!(format_job_line(&event, 1_793_491_200_123), line);
    }
}

fn start_at(ms: u64) -> String {
    format_job_line(&JobEvent::Start { kind: JobKind::ColdBuild, root: "/repo".into() }, ms)
}

#[test]
fn stamp_boundary_crosses_the_signed_limit_by_one_millisecond() {
    assert_eq!(start_at(9_223_372_036_854_775_806), "292278994-08-17T07:12:55.806Z job start cold-build /repo");
    assert_eq!(start_at(9_223_372_036_854_775_807), "292278994-08-17T07:12:55.807Z job start cold-build /repo");
    assert_eq!(start_at(9_223_372_036_854_775_808), "292278994-08-17T07:12:55.808Z job start cold-build /repo");
}

#[test]
fn stamp_boundary_at_the_largest_u64_keeps_the_failed_suffix() {
    assert_eq!(
        format_job_line(&end(Some("boom")), u64::MAX),
        "584556019-04-03T14:25:51.615Z job end watch-sync /p failed: boom"
    );
}

#[test]
fn stamp_boundary_at_a_400_year_cycle_edge_starts_the_next_cycle() {
    assert_eq!(start_at(9_223_377_571_094_400_000), "292279170-01-01T00:00:00.000Z job start cold-build /repo");
    assert_eq!(start_at(9_223_377_571_094_399_999), "292279169-12-31T23:59:59.999Z job start cold-build /repo");
}

#[test]
fn stamp_boundary_keeps_leap_and_normal_days_above_the_limit() {
    assert_eq!(start_at(9_223_378_522_922_096_789), "292279200-02-29T12:34:56.789Z job start cold-build /repo");
    assert_eq!(start_at(9_223_381_678_636_800_001), "292279300-03-01T00:00:00.001Z job start cold-build /repo");
}
