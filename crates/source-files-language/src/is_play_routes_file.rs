//! `is_play_routes_file`: the Play Framework's extensionless routes file.

/// `conf/routes` (at any depth) or an included `*.routes` file. It has no grammar: the fork routes it through the
/// no-symbol path and its Play resolver extracts the routes.
pub fn is_play_routes_file(file_path: &str) -> bool {
    file_path == "conf/routes" || file_path.ends_with("/conf/routes") || file_path.ends_with(".routes")
}
