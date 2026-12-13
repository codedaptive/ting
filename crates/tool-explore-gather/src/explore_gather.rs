//! One explore call's candidate evidence, never shared between sessions.
use graph::graph::traversal::Subgraph;
use search::search::paths::QueryLineAnchor;
use std::collections::{HashMap, HashSet};
use tool_explore_session::ExploreLineRange;
pub struct ExploreGather {
    pub query: String,
    pub match_query: String,
    pub subgraph: Subgraph,
    pub pinned: Vec<String>,
    pub unresolved_paths: Vec<String>,
    /// Query path spans that match no indexed file and lie outside a partial folder, kept apart from
    /// `unresolved_paths` so the answer says why they found nothing.
    pub outside_paths: Vec<String>,
    pub anchors: Vec<QueryLineAnchor>,
    pub anchor_spans: HashMap<String, Vec<ExploreLineRange>>,
    pub set_aside_note: String,
    pub exact_ids: HashSet<String>,
    pub named_ids: HashSet<String>,
    pub tier_ids: HashSet<String>,
    /// First admitted tier seeds, in query-token and selected-definition order, for stable type rescue.
    /// Contains each tier_ids member once; append only when inserting a new member into tier_ids.
    pub tier_order: Vec<String>,
    pub named_type_files: HashSet<String>,
    pub glue_ids: HashSet<String>,
    pub unresolved_names: Vec<String>,
    pub focus_dropped: bool,
    pub low_confidence: bool,
}
