//! `rust_module_name`: the module a Rust file is, by its name.

/// The module a Rust file is by its path (the fork's `rustModuleName`): `src/glob.rs` → `glob`, `src/walk/mod.rs` →
/// `walk`; a `lib.rs` or `main.rs` is its directory's.
pub fn rust_module_name(file_path: &str) -> &str {
    let mut parts = file_path.rsplit('/');
    let last = parts.next().unwrap_or(file_path);
    let base = last.strip_suffix(".rs").unwrap_or(last);
    if matches!(base, "mod" | "lib" | "main") {
        parts.next().unwrap_or(base)
    } else {
        base
    }
}
