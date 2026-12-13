//! Build durable rows and observe claims before the scheduler applies priority.

use crate::{rows::kit_job, BuilderQueue, QueuedJob};
use queuekit::{Job, PersistenceKitBackend, HLC};

pub fn row(job: &QueuedJob, stamp: HLC) -> Job {
    kit_job(job, stamp).unwrap()
}

impl BuilderQueue {
    pub fn backend(&self) -> &PersistenceKitBackend {
        self.kit.backend()
    }

    pub fn claim_rows(&mut self) -> (&[QueuedJob], (i64, i32)) {
        self.intake().unwrap();
        (&self.waiting, self.last_stamp)
    }
}
