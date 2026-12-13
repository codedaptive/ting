//! `is_ts_class_member`: whether a node is a member a TS/JS class or interface declares itself.

use shared_model::Node;

/// The last segment of the qualifier of `qualified_name` (all before its last `::`), split on `::` or `.`:
/// `Service` of `Service::register`, `Nested` of `Service::Nested::register`, empty with no `::`.
fn owner_segment(qualified_name: &str) -> &str {
    let qualifier = qualified_name.rfind("::").map_or("", |cut| &qualified_name[..cut]);
    qualifier.rsplit("::").next().and_then(|s| s.rsplit('.').next()).unwrap_or("")
}

/// Whether `n` lies within `cls`'s lines and its owner segment is `cls`'s name (fork `tsMethodUpChain`'s members,
/// `name-matcher.ts:30601-30603`). The caller checks that `n` is in `cls`'s file.
pub fn is_ts_class_member(n: &Node, cls: &Node) -> bool {
    n.start_line >= cls.start_line && n.end_line <= cls.end_line && owner_segment(&n.qualified_name) == cls.name
}
