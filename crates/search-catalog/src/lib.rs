//! The in-memory node catalog and the candidate sources that search it without a sidecar.

mod candidate;
pub mod exact_name_supplement;
mod field_filters_can_match;
mod filter_only_candidates;
mod fuzzy_candidates;
pub mod like_candidates;
mod node_catalog;
mod node_catalog_context_candidates;
mod node_catalog_from_rows;
mod node_catalog_refresh;
mod node_catalog_segment_candidate_names;
mod node_catalog_segment_seed_names;
pub use candidate::Candidate;
pub use candidate::CandidateFilters;
pub use exact_name_supplement::exact_name_supplement;
pub use field_filters_can_match::field_filters_can_match;
pub use filter_only_candidates::filter_only_candidates;
pub use fuzzy_candidates::fuzzy_candidate_page;
pub use fuzzy_candidates::fuzzy_candidates;
pub use like_candidates::like_candidates;
pub use like_candidates::like_gate_rejects;
pub use node_catalog::NodeCatalog;
