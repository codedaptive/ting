//! `ends_at_scope_boundary`: does a qualified name end with a written name at a scope boundary?

/// Whether `qualified_name` is `name`, or ends with it right after a scope separator: `::`, or the `.` of a dotted
/// package, namespace, object path or config key.
pub fn ends_at_scope_boundary(qualified_name: &str, name: &str) -> bool {
    match qualified_name.strip_suffix(name) {
        Some(before) => before.is_empty() || before.ends_with("::") || before.ends_with('.'),
        None => false,
    }
}
