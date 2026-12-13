//! Apply rule 64 to the facts extracted from a function and its callers.

mod call_site_side_effects;
mod inline_verdict;
mod reason_word;

pub use call_site_side_effects::call_site_side_effects;
pub use inline_verdict::inline_verdict;
pub use reason_word::reason_word;
