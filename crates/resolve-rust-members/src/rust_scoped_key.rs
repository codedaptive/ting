//! `rust_scoped_key`: the key a reference the scope answered is remembered by.

use resolve_base_model::types::UnresolvedRef;

/// The key `r` is kept under in `RustMemo::scoped` once `match_rust_use_bound_name` answered it from the scope around
/// it: its node, name, kind, file and position (the fork keeps the reference object itself in a `WeakSet`).
pub fn rust_scoped_key(r: &UnresolvedRef) -> String {
    format!(
        "{}\0{}\0{}\0{}\0{}:{}",
        r.from_node_id,
        r.reference_name,
        r.reference_kind.as_str(),
        r.file_path,
        r.line,
        r.column
    )
}
