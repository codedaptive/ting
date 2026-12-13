//! `OrphansReport`: what `find_orphans` found among the added symbols.

use super::{Excluded, GuessedEntry, OrphanEntry};

/// The fork's `OrphansReport`: how many symbols were added, the orphaned ones, the ones orphaned unless the guess
/// is right, the excluded counts, the changed files whose pre-image could not be read, and the indexed files the
/// text-mention search could not read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OrphansReport {
    pub added: usize,
    pub orphans: Vec<OrphanEntry>,
    pub guessed: Vec<GuessedEntry>,
    pub excluded: Excluded,
    pub pre_image_unread: usize,
    pub search_unread: usize,
    /// How many failed references are evidence for at least one guessed entry, each counted once however many
    /// entries it is evidence for: the count of the `unresolved` completeness reason (SPEC-codegraph-server rule 46).
    /// Entries of one name can see different subsets of the references, and each keeps only `EVIDENCE_KEPT` of
    /// them, so the count is taken where every reference is seen (`unresolved_check`). Neither renderer prints it.
    pub unresolved_refs: usize,
}
