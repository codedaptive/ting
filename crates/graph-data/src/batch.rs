/// The collection side of BM25 on one layer, net of the files a layer above it holds: `documents` is how many live
/// nodes it has (FTS5's `xRowCount`), `tokens` the sum of their token counts (`xColumnTotalSize(-1)`). Counts, not
/// an average, so layers' totals add up.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SearchTotals {
    /// Live nodes.
    pub documents: u64,
    /// Their tokens, repeats included.
    pub tokens: u64,
}

/// The counts of one synthesis replace.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SynthesisReplaceReport {
    /// Synthesized edges deleted: the whole earlier set.
    pub removed_edges: usize,
    /// New edges stored.
    pub inserted_edges: usize,
    /// New edges not stored because the same edge (source, target, kind, line, column) already was.
    pub duplicate_edges: usize,
    /// `synthesis_inputs` rows written: the distinct input files the index holds as files.
    pub inputs: usize,
}
