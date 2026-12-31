//! One layer's index state as an answer names it (SPEC-ting-server rules 52 and 53). A type with no behaviour has
//! no sibling test; text_state's and json_state's tests prove how it is read.

/// A layer's recorded revision (None for `no revision` or JSON null) and its write count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexLayer {
    pub revision: Option<String>,
    pub writes: u64,
}
