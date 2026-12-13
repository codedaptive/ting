//! `vue_route_id`: the id of a config-declared route (fork frameworks/vue-router.ts:215-218).

/// `route:<file>:<line>:<path>:vue`: rebuilt from a node's own fields, it tells this resolver's routes from any
/// other's.
pub(crate) fn vue_route_id(file_path: &str, line: u32, path: &str) -> String {
    format!("route:{file_path}:{line}:{path}:vue")
}
