use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use super::deadline_action::DeadlineVerdict;
use super::deadline_verdict::deadline_verdict;
use super::job_clock::JobClock;
use super::stop_message::stop_message;
use ::host_lock::fault_log::{Fault, FaultLog, FaultReason};

pub(super) fn check_deadlines(
    clocks: &mut HashMap<String, JobClock>,
    flags: &HashMap<String, Arc<AtomicBool>>,
    now_ms: u64,
    grace: Duration,
    log: &dyn FaultLog,
) -> Option<String> {
    for (id, clock) in clocks {
        match deadline_verdict(clock, now_ms, grace) {
            DeadlineVerdict::Running => continue,
            DeadlineVerdict::End => {
                clock.ended = true;
                return Some(id.clone());
            }
            DeadlineVerdict::Stop => {
                clock.stopped_ms = Some(now_ms);
                clock.stop = Some(stop_message(clock.kind, &clock.deadline));
                if let Some(flag) = flags.get(id) {
                    flag.store(true, Ordering::Release);
                }
                log.record(&Fault {
                    reason: FaultReason::JobDeadline,
                    folder: PathBuf::from(&clock.root),
                    lost: Duration::from_millis(now_ms.saturating_sub(clock.started_ms)),
                });
            }
        }
    }
    None
}
