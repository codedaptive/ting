//! `EVIDENCE_KEPT`: how many unresolved references and mentions `find_orphans` keeps per guessed entry.

/// The fork's `EVIDENCE_KEPT`: the unresolved references and the mentions kept per guessed entry; the counts carry
/// the rest. The JSON report caps every evidence list at this number too.
pub const EVIDENCE_KEPT: usize = 20;
