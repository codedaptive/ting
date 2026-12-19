use super::BuilderQueue;
use ::host_lock::fault_log::Fault;

impl BuilderQueue {
    pub fn take_orphans(&mut self) -> Vec<Fault> {
        std::mem::take(&mut self.orphans)
    }
}
