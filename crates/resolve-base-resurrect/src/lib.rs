//! The reference behind a resolution edge whose target is going away (fork `src/resolution/resurrect-ref.ts`),
//! shared by every sync path that removes nodes other files point at.

pub mod resurrect_ref_from_dropped_edge;
pub use resurrect_ref_from_dropped_edge::resurrect_ref_from_dropped_edge;
