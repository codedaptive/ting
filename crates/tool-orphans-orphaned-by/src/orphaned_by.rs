//! The rules of Xiu's B3 `orphaned_by` (server spec rule 61): one step of which further symbols a deleted
//! set leaves unreached (`find_orphaned_by`), built on `orphans`' own rules (`counted_uses`, `inside_of`,
//! `exclusion`, `failed_refs_named`, the text-mention search).

mod find_orphaned_by;
mod in_set;
mod kept_candidates;
mod orphaned_by_step;
mod unmentioned;
mod unnamed_by_failed_refs;
pub use find_orphaned_by::find_orphaned_by;
pub use orphaned_by_step::OrphanedByStep;
