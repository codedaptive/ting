//! Race a builder sync against the fresh checkpoint deadline.

mod fresh_outcome;
mod raced_fresh_wait;

pub use fresh_outcome::FreshOutcome;
pub use raced_fresh_wait::raced_fresh_wait;
