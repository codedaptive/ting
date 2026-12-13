//! `rust_path_claim`: the one `#[path]` declaration that loads a file as a module.

use resolve_rust_layout::RustPathDecl;
use crate::rust_path_loaders::rust_path_loaders;
use crate::rust_cx::RustCx;

/// The one `#[path]` declaration that loads `file` as a module (fork 4fdda779 name-matcher.ts:10299-10307); `None` for
/// a file the regular rules place, one no such declaration loads, or one several do (tests that each load a shared
/// helper: which module it is then depends on the crate being built).
pub fn rust_path_claim(file: &str, cx: RustCx) -> Option<RustPathDecl> {
    match rust_path_loaders(file, cx).as_slice() {
        [only] => Some(only.clone()),
        _ => None,
    }
}
