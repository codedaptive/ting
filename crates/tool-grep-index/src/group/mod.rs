//! The grouping stage: hits attributed to their enclosing symbols, ranked, and the whole grep answer.

mod assign_ids;
mod grep_index;
mod group_hits;
mod in_degree;
mod in_degree_counts;
mod saved_for;
pub use assign_ids::assign_ids;
pub use grep_index::grep_index;
pub use in_degree::in_degree;
pub use in_degree_counts::InDegreeCounts;
pub use saved_for::saved_for;
