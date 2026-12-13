//! `EXTRACTION_VERSION`: the shape and depth of what extraction writes into the graph.

/// The fork's `EXTRACTION_VERSION` (`src/extraction/extraction-version.ts`). Unlike the schema version, it tracks the
/// extracted content (node kinds, edges, synthesizers, resolver coverage): an index built by an engine with a lower
/// number is structurally fine but missing what a newer extractor produces, which only a re-index fixes, so status
/// uses it to recommend one. Both tools read one index, so this moves with the fork's.
pub const EXTRACTION_VERSION: u32 = 28;
