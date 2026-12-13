//! Resolve pending references and synthesize edges after extraction.

mod link_and_prune;
mod parallel_resolve_for;
mod resolve_scoped_step;
mod resolve_step;
mod synthesis_step;

pub use link_and_prune::link_and_prune;
pub use resolve_scoped_step::resolve_scoped_step;
pub use resolve_step::resolve_step;
