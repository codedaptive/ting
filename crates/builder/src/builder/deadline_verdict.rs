use std::time::Duration;

use super::deadline_action::DeadlineVerdict;
use super::job_clock::JobClock;

pub(super) fn deadline_verdict(clock: &JobClock, now_ms: u64, grace: Duration) -> DeadlineVerdict {
    if clock.ended {
        return DeadlineVerdict::Running;
    }
    let elapsed = |since| Duration::from_millis(now_ms.saturating_sub(since));
    match clock.stopped_ms {
        Some(stop) if elapsed(stop) >= grace => DeadlineVerdict::End,
        None if elapsed(clock.started_ms) >= clock.deadline.limit => DeadlineVerdict::Stop,
        _ => DeadlineVerdict::Running,
    }
}
