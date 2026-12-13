//! Empty shortlists may explain why the visible key is too generic, but do not invent a target.
use crate::BoundaryCandidate;
pub(crate) struct BoundaryShortlist {
    pub candidates: Vec<BoundaryCandidate>,
    pub note: Option<String>,
}
