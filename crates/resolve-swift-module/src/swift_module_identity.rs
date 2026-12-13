//! `swift_module_identity`: a SwiftPM module's identity for sameness.

use crate::dir_segments::dir_segments;
use crate::module_dir_index::module_dir_index;

/// The path's directories up to and including the module directory `swift_module` names, joined by `/`:
/// `Packages/P/Sources/Core/A.swift` is `Packages/P/Sources/Core`, so two packages' `Core` targets differ. `None` when
/// `swift_module` is `None`.
pub fn swift_module_identity(file_path: &str) -> Option<String> {
    let dirs = dir_segments(file_path);
    let at = module_dir_index(&dirs)?;
    Some(dirs[..=at].join("/"))
}
