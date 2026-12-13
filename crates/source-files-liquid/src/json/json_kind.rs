//! `JsonKind`: what one value `parse_json` read is.

/// A JSON value's kind. Strings and object keys are their decoded UTF-16 units (a lone surrogate escape stays as
/// written, as in a JavaScript string); a number is its source text. A container holds its children as indices
/// into the `Vec<JsonValue>` `parse_json` returns, so no value owns another and nothing recurses on drop.
#[derive(Debug, Clone, PartialEq)]
pub enum JsonKind {
    /// The properties in source order, duplicates kept: (key, index of the value).
    Object(Vec<(Vec<u16>, usize)>),
    /// The indices of the elements, in order.
    Array(Vec<usize>),
    String(Vec<u16>),
    Number(String),
    Bool(bool),
    Null,
}
