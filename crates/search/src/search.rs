//! Node search and the query helpers shared by the tools.

pub use search_paths as paths;
pub use search_query as query;
pub use search_scoring as scoring;
pub use search_segments as segments;
pub use search_text::{is_js_whitespace, js_length};
pub use search_writer::{search_sink, SearchSink};

/// The search sidecar beside the index, written by the builder and read by the server.
pub mod corpus {
    pub use search_reader::{PhraseMatches, SearchReader};
    pub use search_sidecar::search_sidecar_path;
    pub use search_writer::SearchWriter;
}

/// Search over the node catalog and the sidecar, with FTS5 scoring.
pub mod rank {
    pub use search_bm25::*;
    pub use search_catalog::{
        exact_name_supplement, field_filters_can_match, filter_only_candidates, fuzzy_candidates,
        like_candidates, Candidate, CandidateFilters, NodeCatalog,
    };
    pub use search_rank::*;
}
