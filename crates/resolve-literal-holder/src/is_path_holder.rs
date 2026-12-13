//! `is_path_holder`: whether a holder was hung on a dotted path (fork name-matcher.ts:15662).

use shared_model::Node;

/// Whether a constant or variable was hung on a dotted path by assignment (`App.utils = {…}`) rather than declared:
/// the last `::` segment of its qualified name holds a `.` (fork `isPathHolder`, name-matcher.ts:15662-15664).
pub fn is_path_holder(n: &Node) -> bool {
    n.qualified_name.rsplit("::").next().is_some_and(|last| last.contains('.'))
}
