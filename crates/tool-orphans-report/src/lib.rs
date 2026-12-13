//! The orphans report: the entries `find_orphans` lists, their evidence, the excluded counts, and the report with
//! the range it was read from (fork orphans.ts and render.ts types).

mod evidence_kept;
mod excluded;
mod guess_edge;
mod guessed_entry;
mod mention_evidence;
mod orphan_entry;
mod orphans_output;
mod orphans_report;
mod unresolved_evidence;
pub use evidence_kept::EVIDENCE_KEPT;
pub use excluded::Excluded;
pub use guess_edge::GuessEdge;
pub use guessed_entry::GuessedEntry;
pub use mention_evidence::MentionEvidence;
pub use orphan_entry::OrphanEntry;
pub use orphans_output::OrphansOutput;
pub use orphans_report::OrphansReport;
pub use unresolved_evidence::UnresolvedEvidence;
