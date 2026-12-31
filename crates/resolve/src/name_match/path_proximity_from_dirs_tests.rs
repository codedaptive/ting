// codechi:test zut
//! Directory proximity: 15 points per shared directory, capped at 80.

use super::path_proximity_from_dirs::path_proximity_from_dirs;

#[test]
fn fifteen_points_per_shared_directory() {
    let dirs = ["apps", "app_a", "src"];
    assert_eq!(path_proximity_from_dirs(&dirs, "apps/app_a/src/x.py"), 45);
    assert_eq!(path_proximity_from_dirs(&dirs, "apps/app_b/src/x.py"), 15);
    assert_eq!(path_proximity_from_dirs(&dirs, "lib/x.py"), 0);
}

#[test]
fn capped_at_eighty() {
    let dirs = ["a", "b", "c", "d", "e", "f"];
    assert_eq!(path_proximity_from_dirs(&dirs, "a/b/c/d/e/f/x.py"), 80);
}
