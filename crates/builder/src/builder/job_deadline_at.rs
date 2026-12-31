use std::collections::HashMap;

use super::job_clock::JobClock;

pub(super) fn job_deadline_at(clocks: &HashMap<String, JobClock>, id: &str) -> Option<u64> {
    let clock = clocks.get(id)?;
    let limit_ms = u64::try_from(clock.deadline.limit.as_millis()).unwrap_or(u64::MAX);
    Some(clock.started_ms.saturating_add(limit_ms))
}
