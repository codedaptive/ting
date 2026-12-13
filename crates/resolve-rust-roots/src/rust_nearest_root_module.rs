//! `rust_nearest_root_module`: the crate root nearest above a file no manifest covers.

use resolve_rust_layout::rust_join;
use crate::rust_module::RustModule;
use resolve_rust_layout::rust_parent_dir;
use resolve_rust_context::RustCx;

/// How many directories the walk up looks into.
const MAX_LEVELS: usize = 64;

/// For a file no manifest the project holds covers (sources indexed without their `Cargo.toml`), the first `lib.rs` or
/// `main.rs` up its directories, as a crate root (the fork's `rustNearestRootModule`); `None` for none.
pub(crate) fn rust_nearest_root_module(file_path: &str, cx: RustCx) -> Option<RustModule> {
    let mut dir = rust_parent_dir(file_path).to_string();
    for _ in 0..MAX_LEVELS {
        for name in ["lib.rs", "main.rs"] {
            let file = rust_join(&dir, name);
            if cx.ctx.file_exists(&file) {
                return Some(RustModule { file, dir, block: None, root: true, alt: None });
            }
        }
        if dir.is_empty() {
            return None;
        }
        dir = rust_parent_dir(&dir).to_string();
    }
    None
}
