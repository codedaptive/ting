//! `JsonValue`: one value `parse_json` read, with where it starts.

use super::JsonKind;

/// A JSON value and the UTF-16 offset of its first unit in the text (the opening quote of a string, the `{` of an
/// object), the `offset` the npm `jsonc-parser`'s `parseTree` gives its nodes.
#[derive(Debug, Clone, PartialEq)]
pub struct JsonValue {
    pub offset: usize,
    pub kind: JsonKind,
}
