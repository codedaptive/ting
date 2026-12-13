//! Bounded named call paths, runtime boundaries and source-derived branch labels.

mod boundary_candidate;
mod boundary_shortlist;
mod build_dynamic_boundaries;
mod shortlist_boundary_candidates;

use boundary_candidate::BoundaryCandidate;
use boundary_shortlist::BoundaryShortlist;
pub use build_dynamic_boundaries::build_dynamic_boundaries;
use shortlist_boundary_candidates::shortlist_boundary_candidates;
