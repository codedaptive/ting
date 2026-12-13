//! `rust_file_module`: the module a Rust file is, at its own top level.

use resolve_rust_context::is_rust_target_root;
use crate::rust_module::RustModule;
use resolve_rust_layout::rust_parent_dir;
use resolve_rust_context::rust_path_claim;
use resolve_rust_context::RustCx;

/// The module `file_path` is at its own top level (fork 4fdda779 name-matcher.ts:10309-10317): a target root's or a
/// `mod.rs`'s directory is its file's; `src/sync.rs`'s is `src/sync`. A file one `#[path]` loads owns its directory,
/// as a `mod.rs` does: rustc reads every `#[path]` file so.
pub fn rust_file_module(file_path: &str, cx: RustCx) -> RustModule {
    if rust_path_claim(file_path, cx).is_some() {
        let dir = rust_parent_dir(file_path).to_string();
        return RustModule { file: file_path.to_string(), dir, block: None, root: false, alt: None };
    }
    let root = is_rust_target_root(file_path, cx);
    let dir = if root || file_path.ends_with("/mod.rs") || file_path == "mod.rs" {
        rust_parent_dir(file_path).to_string()
    } else {
        file_path.strip_suffix(".rs").unwrap_or(file_path).to_string()
    };
    RustModule { file: file_path.to_string(), dir, block: None, root, alt: None }
}
