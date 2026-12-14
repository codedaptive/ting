//! `module_path_json`: C1's answer for one file, as JSON.

use ::resolve_rust_layout::ModulePath;
use serde_json::{json, Value};

/// C1's answer (server spec rule 62) for `file`, the index's repo-relative key, read as `language`: its disk `hash`
/// (null when the file is not on disk yet) and `found`'s module path, crate name and parent. With no `found`, the
/// file has no module path: `module_path` is null and `not_found` says why in plain words.
pub fn module_path_json(file: &str, hash: Option<&str>, language: &str, found: Option<&ModulePath>) -> Value {
    match found {
        Some(found) => json!({
            "file": file,
            "hash": hash,
            "language": language,
            "module_path": found.module_path,
            "crate": found.crate_name,
            "parent": found.parent,
        }),
        None => json!({
            "file": file,
            "hash": hash,
            "language": language,
            "module_path": null,
            "not_found": no_module_path(file, language),
        }),
    }
}

/// Why `file` has no module path in `language`, in plain words.
fn no_module_path(file: &str, language: &str) -> String {
    match language {
        "python" => format!("{file} has no Python module path: no Python source root holds it."),
        _ => format!("{file} has no {language} module path: no mod declaration reaches it from a crate root."),
    }
}
