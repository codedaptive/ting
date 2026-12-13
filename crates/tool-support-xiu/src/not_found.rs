//! `not_found`: the miss a Xiu symbol answer gives when no symbol matches.

use serde_json::{json, Value};

/// Where the did-you-mean hint starts in `find_all_symbols`' note; the miss carries the hint from here on.
const DID_YOU_MEAN: &str = "Did you mean: ";

/// `{"candidates": [], "not_found": ...}`: no symbol by `query`, followed by `note`'s did-you-mean hint in plain
/// words when it has one (the aggregation note is never carried).
pub fn not_found(query: &str, note: &str) -> Value {
    let hint = note.find(DID_YOU_MEAN).map_or(String::new(), |at| format!(" {}", &note[at..]));
    json!({"candidates": [], "not_found": format!("No symbol named \"{query}\" in the index.{hint}")})
}
