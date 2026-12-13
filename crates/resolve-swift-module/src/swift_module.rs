//! `swift_module`: the SwiftPM module a Swift file belongs to.

use crate::dir_segments::dir_segments;
use crate::module_dir_index::module_dir_index;
use crate::module_of::ModuleOf;
use crate::swift_module_name::swift_module_name;

/// A file's SwiftPM module from its path alone: the directory after the last `Sources` or `Tests` directory, when a
/// further directory follows it (`Sources/<Target>/...`, `Tests/<Target>/...`). The directory is the id (it decides
/// sameness) and its c99name the name. `None` for any other layout (an Xcode project, a file directly under
/// `Sources/`). Package.swift is not read, so a target whose `path:` names it differently is still named by its
/// directory. Index facts only: nothing here reads a file.
pub fn swift_module(file_path: &str) -> Option<ModuleOf> {
    let dirs = dir_segments(file_path);
    let dir = dirs[module_dir_index(&dirs)?];
    Some(ModuleOf {
        id: dir.to_string(),
        name: swift_module_name(dir),
    })
}
