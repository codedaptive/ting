//! Exact for reference resolution.

mod is_fuzzy_survivor;
mod match_by_exact_name;
mod match_fuzzy;

pub use match_fuzzy::match_fuzzy;
pub use match_by_exact_name::match_by_exact_name;
