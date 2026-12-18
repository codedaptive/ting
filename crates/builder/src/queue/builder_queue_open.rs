use std::path::Path;
use std::sync::Arc;

use super::builder_lease::BuilderLease;
use super::builder_stream::builder_stream;
use super::open_kit::open_kit;
use super::{BuilderQueue, BuilderQueueError, QueueClock, BUILDER_QUEUE_FILENAME};

impl BuilderQueue {

    pub fn open(state_dir: &Path, clock: Arc<dyn QueueClock>) -> Result<BuilderQueue, BuilderQueueError> {
        let path = state_dir.join(BUILDER_QUEUE_FILENAME);
        let kit = open_kit(&path)?;
        let lease = BuilderLease::take(&path)?.ok_or_else(|| BuilderQueueError::Busy { path: path.clone() })?;
        kit.backend()
            .reclaim_in_flight_for_stream(&builder_stream())
            .map_err(|err| BuilderQueueError::Kit(err.to_string()))?;
        let mut queue = BuilderQueue {
            kit,
            path,
            clock,
            bases: Default::default(),
            repos: Default::default(),
            runners: Default::default(),
            waiting: Vec::new(),
            running: Vec::new(),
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
        Ok(queue)
    }
}
