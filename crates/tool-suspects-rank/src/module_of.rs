//! `module_of`: the module a file belongs to, for the missing-import flag (fork `moduleOf`).

use super::{rust_crate, CargoMember};
use resolve::swift::module::{swift_module, ModuleOf};

/// Swift: its SwiftPM module; Rust: its Cargo crate; any other language: unknown (`None`).
pub(crate) fn module_of(language: &str, file_path: &str, members: &[CargoMember]) -> Option<ModuleOf> {
    match language {
        "swift" => swift_module(file_path),
        "rust" => rust_crate(file_path, members),
        _ => None,
    }
}
