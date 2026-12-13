//! `GuessedEntry`: an added symbol that is orphaned unless the evidence against it is right.

use super::{GuessEdge, MentionEvidence, OrphanEntry, UnresolvedEvidence};

/// The fork's `GuessedEntry`: the entry, then its evidence. `edges` holds every guess edge; `unresolved` and
/// `mentions` hold at most `EVIDENCE_KEPT` each. The counts are the full numbers `find_orphans` computed, which can
/// exceed the lists kept.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GuessedEntry {
    pub entry: OrphanEntry,
    pub edges: Vec<GuessEdge>,
    pub unresolved: Vec<UnresolvedEvidence>,
    pub mentions: Vec<MentionEvidence>,
    pub edge_count: usize,
    pub unresolved_count: usize,
    pub mention_count: usize,
}
