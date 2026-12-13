//! `rust_path_loaders`: the `#[path]` declarations that load a file the regular rules don't place.

use std::sync::Arc;
use resolve_rust_layout::RustPathDecl;
use crate::rust_placed_by_name::rust_placed_by_name;
use crate::rust_cx::RustCx;
use std::collections::HashMap;
use crate::rust_path_decls_in::rust_path_decls_in;

/// The `#[path]` declarations that load `file`, for a Rust file the regular rules don't place
/// (`rust_placed_by_name`); none for one they do, or a file that is not Rust (fork 4fdda779
/// name-matcher.ts:10255-10270). Only then is every Rust file of the project read for its declarations.
pub(crate) fn rust_path_loaders(file: &str, cx: RustCx) -> Arc<Vec<RustPathDecl>> {
    if let Some(hit) = cx.memo.path_loaders.get(file) {
        return hit;
    }
    let loaders = if !file.ends_with(".rs") || rust_placed_by_name(file, cx) {
        Vec::new()
    } else {
        rust_path_loads(cx).get(file).cloned().unwrap_or_default()
    };
    cx.memo.path_loaders.put(file.to_string(), Arc::new(loaders))
}

/// Each file a `#[path]` of the project loads → the declarations that load it, in the index's file order: every
/// indexed file's declarations, read once per memo (fork 4fdda779 name-matcher.ts:10175-10190). A declaration with no
/// known target (a `cfg_attr` one, one leaving the project) loads nothing.
pub(crate) fn rust_path_loads(cx: RustCx) -> Arc<HashMap<String, Vec<RustPathDecl>>> {
    if let Some(hit) = cx.memo.path_loads.get("") {
        return hit;
    }
    let mut out: HashMap<String, Vec<RustPathDecl>> = HashMap::new();
    for file in cx.ctx.get_all_files() {
        for decl in rust_path_decls_in(&file, cx).iter() {
            if let Some(target) = &decl.target {
                out.entry(target.clone()).or_default().push(decl.clone());
            }
        }
    }
    cx.memo.path_loads.put(String::new(), Arc::new(out))
}
