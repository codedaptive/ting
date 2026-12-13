//! Score, information value and explicit query identity fund one ranked file.
#[derive(Clone)]
pub struct ExploreAllocationCandidate {
    pub path: String,
    pub score: f64,
    pub worth: f64,
    pub spine: bool,
    pub pinned: bool,
    pub named: bool,
}
