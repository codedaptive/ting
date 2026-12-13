//! `module_path`: how other files name a Rust or Python file's items, for callers outside the crate.

use resolve_rust_modules::rust_module_path;
use resolve_scope_data::RustMemo;
use resolve_rust_context::RustCx;
use resolve_rust_layout::ModulePath;
use resolve_base_model::context::ResolutionContext;
use resolve_base_paths_import::{build_python_module_index, python_dotted_name};

/// `file`'s module path in `language` (Tessera's language name): a `.rs` file's for `rust`, walked as the Rust
/// resolver walks its crate's `mod` declarations; a `.py` file's dotted name for `python`, below the longest root of
/// the Python module index, with no crate or parent. `None` for any other language or extension, and for a file with no module
/// path. Each call builds a local `RustMemo` (or Python module index), so it reads the project afresh.
pub fn module_path(ctx: &dyn ResolutionContext, file: &str, language: &str) -> Option<ModulePath> {
    match language {
        "rust" if file.ends_with(".rs") => {
            let memo = RustMemo::default();
            rust_module_path(file, RustCx { ctx, memo: &memo })
        }
        "python" if file.ends_with(".py") => python_dotted_name(file, &build_python_module_index(ctx))
            .map(|module_path| ModulePath { module_path, crate_name: None, parent: None }),
        _ => None,
    }
}
