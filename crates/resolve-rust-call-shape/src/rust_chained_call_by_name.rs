//! `rust_chained_call_by_name`: every strategy and gate sees the bare chain-tail call, not its receiver spelling.

use resolve_rust_members::rust_scoped_key;
use resolve_rust_types::rust_captures;
use resolve_rust_context::RustCx;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

pub fn rust_chained_call_by_name(r: &UnresolvedRef, cx: RustCx) -> Option<UnresolvedRef> {
    if r.language != Language::Rust || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return None;
    }
    let m = rust_captures(
        r"^(self|[A-Za-z_]\w*)((?:\.(?:[A-Za-z_]\w*(?:\(\))?|\d+))+)\.([A-Za-z_]\w*)$",
        &r.reference_name,
    )?;
    let mut chain: Vec<String> = m[2][1..].split('.').map(String::from).collect();
    if m[1] == "self" && chain.len() == 1 && rust_captures(r"^[A-Za-z_]\w*$", &chain[0]).is_some() {
        return None;
    }
    chain.insert(0, m[1].clone());
    let mut by_name = r.clone();
    by_name.reference_name = m[3].clone();
    cx.memo.chains.put(rust_scoped_key(&by_name), chain);
    Some(by_name)
}
