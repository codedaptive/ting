use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use super::deadline_action::DeadlineVerdict;
use super::deadline_verdict::deadline_verdict;
use super::job_clock::JobClock;
use super::stop_message::stop_message;

pub(super) fn check_deadlines(
    clocks: &mut HashMap<String, JobClock>,
    flags: &HashMap<String, Arc<AtomicBool>>,
    now_ms: u64,
    grace: Duration,
) -> Option<String> {
    for (id, clock) in clocks {
        match deadline_verdict(clock, now_ms, grace) {
            DeadlineVerdict::Running => continue,
            DeadlineVerdict::End => return Some(id.clone()),
            DeadlineVerdict::Stop => {
                clock.stopped_ms = Some(now_ms);
                clock.stop = Some(stop_message(clock.kind, &clock.deadline));
                if let Some(flag) = flags.get(id) {
                    flag.store(true, Ordering::Release);
                }
            }
        }
    }
    None
}
