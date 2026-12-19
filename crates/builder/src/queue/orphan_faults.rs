use std::collections::HashMap;
use std::time::Duration;

use super::QueuedJob;
use ::host_lock::fault_log::{Fault, FaultReason};

pub(super) fn orphan_faults(
    in_flight: &[QueuedJob],
    starts: &HashMap<String, u64>,
    now_ms: u64,
) -> Vec<Fault> {
    in_flight
        .iter()
        .filter_map(|job| {
            Some(Fault {
                reason: FaultReason::DeadProcess,
                folder: job.root.clone().into(),
                lost: Duration::from_millis(now_ms.saturating_sub(*starts.get(&job.id)?)),
            })
        })
        .collect()
}
