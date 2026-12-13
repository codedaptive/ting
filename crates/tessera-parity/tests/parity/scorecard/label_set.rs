//! One example repository's labels file, read.
use crate::scorecard::LabelRow;

/// The labels of one example: its name, its language, its kind of hard case (`ambiguous`, `dynamic`, `generated`,
/// `incomplete` or `plain`) and its rows in file order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelSet {
    pub example: String,
    pub language: String,
    pub kind: String,
    pub rows: Vec<LabelRow>,
}
