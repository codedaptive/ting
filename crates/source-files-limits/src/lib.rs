//! The size and parse-time limits: the fork's `src/file-limits.ts` (the 1 MB limit, the oversize stamp, bounded
//! reads) and `src/extraction/parse-budget.ts` (the request-time parse budget, and the indexing parse budget: its
//! base timeout, its size scaling and the result stored for a parse that timed out).

mod open_source;
mod parse_timeout_ms;
mod parse_within_budget;
mod read_bounded_source;
mod read_bounded_with;
mod stat_of;
pub use parse_timeout_ms::parse_timeout_ms;
pub use parse_within_budget::parse_within_budget;
pub use read_bounded_source::read_bounded_source;
pub use stat_of::{stat, stat_of};

#[cfg(feature = "test-support")]
pub use open_source::open_source;
#[cfg(feature = "test-support")]
pub use read_bounded_with::read_bounded_with;
