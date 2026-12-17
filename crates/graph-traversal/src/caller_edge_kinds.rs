//! The edge kinds that make one node a caller of another.

use ::shared_model::EdgeKind;

/// What `get_callers` and `get_callees` follow. `instantiates` is in: constructing a class calls its
/// constructor, so the construction site is a caller of the class (fork #774); `navigates` is the fork's too.
pub(super) const CALLER_EDGE_KINDS: [EdgeKind; 5] = [
    EdgeKind::Calls,
    EdgeKind::References,
    EdgeKind::Imports,
    EdgeKind::Instantiates,
    EdgeKind::Navigates,
];
