//! `module_identity_of`: the SwiftPM module identity of a node's file.

use resolve_swift_module::swift_module_identity;
use shared_model::Node;

/// The `swift_module_identity` of the file `node` is in.
pub fn module_identity_of(node: &Node) -> Option<String> {
    swift_module_identity(&node.file_path)
}
