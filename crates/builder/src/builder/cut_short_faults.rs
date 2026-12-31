use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use super::job_clock::JobClock;
use crate::QueuedJob;
use ::host_lock::fault_log::{Fault, FaultLog, FaultReason};

pub(super) fn cut_short_faults(
    running: &[QueuedJob],
    clocks: &HashMap<String, JobClock>,
    now_ms: u64,
    log: &dyn FaultLog,
) {
    for job in running {
        let Some(clock) = clocks.get(&job.id).filter(|clock| clock.stop.is_none()) else {
            continue;
        };
        log.record(&Fault {
            reason: FaultReason::DeadProcess,
            folder: PathBuf::from(&job.root),
            lost: Duration::from_millis(now_ms.saturating_sub(clock.started_ms)),
        });
    }
}
