//! `SegmentMatch`: one name `IndexedProject::segment_matches` verified against the store, with its representative
//! definition (the fork's `SegmentMatch`, types.ts:539, without `matchedWords`).

use ::shared::NodeKind;

/// A name from the segment vocabulary that still has a definition in the store: the name as indexed, and the kind,
/// file and 1-based start line of its representative definition (the first node of that name, in the store's
/// order, that is not a file or an import).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentMatch {
    pub name: String,
    pub kind: NodeKind,
    pub file_path: String,
    pub start_line: u32,
}
