use std::path::Path;
use std::sync::Arc;

use persistence_kit::{StoragePredicate, TypedValue};

use super::orphan_faults::orphan_faults;
use super::queued_job_from_kit::queued_job_from_kit;
use super::{JOB_ASKED, JOB_STARTS};
use super::builder_lease::BuilderLease;
use super::builder_stream::builder_stream;
use super::open_kit::open_kit;
use super::{BuilderQueue, BuilderQueueError, QueueClock, BUILDER_QUEUE_FILENAME};

impl BuilderQueue {

    pub fn open(state_dir: &Path, clock: Arc<dyn QueueClock>) -> Result<BuilderQueue, BuilderQueueError> {
        let path = state_dir.join(BUILDER_QUEUE_FILENAME);
        let (kit, starts) = open_kit(&path)?;
        let lease = BuilderLease::take(&path)?.ok_or_else(|| BuilderQueueError::Busy { path: path.clone() })?;
        let stream = builder_stream();
        let in_flight: Vec<_> = kit
            .in_flight()
            .map_err(|err| BuilderQueueError::Kit(err.to_string()))?
            .iter()
            .filter(|job| job.stream_id == stream)
            .filter_map(queued_job_from_kit)
            .collect();
        let asked = starts
            .query(JOB_ASKED, None, &[], None, None)
            .map_err(|err| BuilderQueueError::Kit(err.to_string()))?
            .into_iter()
            .filter_map(|mut row| match row.values.remove("id")? {
                TypedValue::Text(id) => Some(id),
                _ => None,
            })
            .collect();
        let started_ms = starts
            .query(JOB_STARTS, None, &[], None, None)
            .map_err(|err| BuilderQueueError::Kit(err.to_string()))?
            .into_iter()
            .filter_map(|mut row| {
                match (row.values.remove("id")?, row.values.remove("started_ms")?) {
                    (TypedValue::Text(id), TypedValue::Int(ms)) => Some((id, u64::try_from(ms).ok()?)),
                    _ => None,
                }
            })
            .collect();
        let orphans = orphan_faults(&in_flight, &started_ms, clock.now_ms());
        kit.backend()
            .reclaim_in_flight_for_stream(&stream)
            .map_err(|err| BuilderQueueError::Kit(err.to_string()))?;
        let mut queue = BuilderQueue {
            kit,
            starts,
            orphans,
            path,
            clock,
            bases: Default::default(),
            repos: Default::default(),
            runners: Default::default(),
            waiting: Vec::new(),
            running: Vec::new(),
            queued_at: Default::default(),
            asked,
            asking: Default::default(),
            closed: false,
            unclaimed: false,
            last_stamp: (0, 0),
            _lease: lease,
            #[cfg(test)]
            clean_ups: 0,
            #[cfg(test)]
            submits: 0,
            #[cfg(test)]
            fail_submit_at: None,
            #[cfg(test)]
            clean_up_error: None,
        };
        queue.intake()?;
        let _ = queue.starts.delete(JOB_STARTS, &StoragePredicate::IsTrue);
        Ok(queue)
    }
}
