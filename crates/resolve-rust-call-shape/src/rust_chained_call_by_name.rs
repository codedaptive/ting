//! `rust_chained_call_by_name`: every strategy and gate sees the bare chain-tail call, not its receiver spelling.

use resolve_rust_members::rust_scoped_key;
use resolve_base_cache::owned_captures;
use resolve_scope_data::RustMemo;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::ReferenceKind;

/// Keep the receiver chain on the run memo and return a reference to its final name.
pub fn rust_chained_call_by_name(r: &UnresolvedRef, memo: &RustMemo) -> Option<UnresolvedRef> {
    if r.language != Language::Rust || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return None;
    }
    let m = owned_captures(
        r"^(self|[A-Za-z_]\w*)((?:\.(?:[A-Za-z_]\w*(?:\(\))?|\d+))+)\.([A-Za-z_]\w*)$",
        &r.reference_name,
    )?;
    let mut chain: Vec<String> = m[2][1..].split('.').map(String::from).collect();
    if m[1] == "self" && chain.len() == 1 && owned_captures(r"^[A-Za-z_]\w*$", &chain[0]).is_some() {
        return None;
    }
    chain.insert(0, m[1].clone());
    let mut by_name = r.clone();
    by_name.reference_name = m[3].clone();
    memo.chains.put(rust_scoped_key(&by_name), chain);
    Some(by_name)
}
