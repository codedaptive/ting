//! `EdgeMarks`: how sure the index is of one edge (SPEC rule 49).

/// The marks an edge carries where a tool shows it, and the confidence they were read from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeMarks {
    /// The resolver bound the call by its name alone (`[name only]`).
    pub name_only: bool,
    /// The edge's confidence is below `SUSPECT_CONFIDENCE_CUTOFF` (`[low confidence <n>]`).
    pub low_confidence: bool,
    /// The edge's confidence: 1 when none is recorded, booleans and numeric strings read as numbers, NaN
    /// when the recorded value cannot be read as one.
    pub confidence: f64,
}
