//! What a member reached through a Python module global is.

use shared_model::Node;

/// The answer of `python_global_receiver_target` (fork `pythonGlobalReceiverTarget`'s `undefined`, `null` or node,
/// name-matcher.ts:1387).
#[derive(Debug, Clone, PartialEq)]
pub enum GlobalTarget {
    /// The receiver is not the file's module global where the reference is (none of that name, or a local shadows it).
    NotGlobal,
    /// It is the global, but no one method or function is its target.
    NoTarget,
    /// The method or function every class the global can hold reaches.
    Node(Node),
}
