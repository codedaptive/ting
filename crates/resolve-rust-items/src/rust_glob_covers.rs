//! `rust_glob_covers`: does one of a file's globs name a candidate's module?

use resolve_rust_layout::rust_module_name;
use resolve_rust_layout::rust_parent_dir;
use resolve_scope_data::RustUses;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// Whether one of the file's globs brings in `candidate`'s module by its name (the fork's `rustGlobCovers`): a glob
/// over the module the candidate's file is, or `use super::*` in a child module, which reaches any file in the call
/// file's directory or its parent's.
pub fn rust_glob_covers(uses: &RustUses, candidate: &Node, r: &UnresolvedRef) -> bool {
    if uses.globs.contains(rust_module_name(&candidate.file_path)) {
        return true;
    }
    if !uses.globs.contains("super") {
        return false;
    }
    let at = rust_parent_dir(&candidate.file_path);
    let own = rust_parent_dir(&r.file_path);
    at == own || at == rust_parent_dir(own)
}
