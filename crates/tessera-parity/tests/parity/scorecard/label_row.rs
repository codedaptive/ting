//! One row of an example's labels: one fact a correct answer must show.

/// One expected fact. `id` is the query, the name the tool is asked about; `answer` is `def`,
/// `callers`, `callees`, `reach`, `reasons:callers` or `reasons:reach`. For a core answer, (`symbol`, `file`,
/// `line`) is one expected entry, `line` the line `symbol` is defined on; a `symbol` of `-` says the answer expects
/// no entries. For a `reasons:` row, `symbol` is one rule-46 reason kind the answer must name, and `file` is `-`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelRow {
    pub id: String,
    pub answer: String,
    pub symbol: String,
    pub file: String,
    pub line: Option<u32>,
}
