use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FreshBudget {
    pub started: Instant,
    pub total_ms: u64,
}
