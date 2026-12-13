//! Offer sync hooks and indexing of ignored repositories.

mod offer_for_repos;
mod offer_watch_fallback;

pub use offer_for_repos::offer_for_repos;
pub use offer_watch_fallback::offer_watch_fallback;
