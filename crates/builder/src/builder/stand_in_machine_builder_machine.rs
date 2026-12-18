use std::sync::atomic::Ordering::SeqCst;

use super::{BuilderMachine, StandInMachine};

impl BuilderMachine for StandInMachine {
    fn cores(&self) -> usize {
        self.cores.load(SeqCst)
    }

    fn available_memory(&self) -> u64 {
        self.available_memory.load(SeqCst)
    }

    fn resident_memory(&self) -> u64 {
        self.resident_memory.load(SeqCst)
    }
}
