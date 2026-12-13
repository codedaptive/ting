//! `rust_module_dir`: the directory a Rust file's private items are visible from.

use crate::rust_parent_dir::rust_parent_dir;

/// The directory of a Rust file's own module subtree (the fork's `rustModuleDir`): `src/net.rs` and `src/net/mod.rs`
/// own `src/net/`; a crate root (`lib.rs` / `main.rs`) owns its directory. A child module reaches its ancestors'
/// private items (`super::`); a sibling or another crate never does.
pub fn rust_module_dir(file_path: &str) -> String {
    let dir = rust_parent_dir(file_path);
    let base = file_path.rsplit('/').next().unwrap_or(file_path);
    if matches!(base, "mod.rs" | "lib.rs" | "main.rs") {
        return if dir.is_empty() { ".".to_string() } else { dir.to_string() };
    }
    let stem = base.strip_suffix(".rs").unwrap_or(base);
    if dir.is_empty() { stem.to_string() } else { format!("{dir}/{stem}") }
}
