//! `candidates_json`: A1's answer when more than one symbol matches.

use crate::symbol_answer::SymbolAnswer;
use ::serde_json::{json, Value};

/// `{"candidates":[...]}`, each entry a candidate's `to_json` object without its `source`.
pub fn candidates_json(candidates: &[SymbolAnswer]) -> Value {
    let entries: Vec<Value> =
        candidates.iter().map(|candidate| SymbolAnswer { source: None, ..candidate.clone() }.to_json()).collect();
    json!({ "candidates": entries })
}
