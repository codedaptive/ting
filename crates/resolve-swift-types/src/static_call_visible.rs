//! `SwiftTypes::static_call_visible`: can a file name a type by Swift's module rule?

use crate::swift_types::SwiftTypes;
use resolve_swift_module::swift_module;
use resolve_swift_module::swift_module_identity;
use shared_model::Node;

impl SwiftTypes<'_> {
    /// Can code in `caller_file` name the type `decl` declares, by Swift's module rule? Yes when `decl`'s SwiftPM
    /// module is not derivable (not gated), when the caller is in that module, or when the module's c99name is one the
    /// caller's file sees (`seen_modules`): one an `import` node of the file names, by the import's name before its first
    /// `.` (`import Kit`, `@testable import Kit`, `import struct Kit.Cache`), or one a seen module re-exports with
    /// `@_exported import`, its own module included. A caller in no derivable module and importing nothing sees no
    /// module's types. Index facts only: the import nodes' names and signatures, never file text.
    pub fn static_call_visible(&self, decl: &Node, caller_file: &str) -> bool {
        let Some(target) = swift_module_identity(&decl.file_path) else {
            return true;
        };
        if swift_module_identity(caller_file).as_deref() == Some(target.as_str()) {
            return true;
        }
        swift_module(&decl.file_path)
            .is_some_and(|m| self.seen_modules(caller_file).contains(&m.name))
    }
}
