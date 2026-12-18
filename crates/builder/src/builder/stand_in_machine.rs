use std::sync::atomic::{AtomicU64, AtomicUsize};

pub struct StandInMachine {
    pub cores: AtomicUsize,
    pub available_memory: AtomicU64,
    pub resident_memory: AtomicU64,
}
