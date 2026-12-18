use std::num::NonZero;

use super::real_machine::RealMachine;
use super::resident_memory_bytes::resident_memory_bytes;
use ::builder::BuilderMachine;

impl BuilderMachine for RealMachine {
    fn cores(&self) -> usize {
        std::thread::available_parallelism().map_or(1, NonZero::get)
    }

    fn available_memory(&self) -> u64 {
        ::index::memory_budget_bytes()
    }

    fn resident_memory(&self) -> u64 {
        resident_memory_bytes()
    }
}
