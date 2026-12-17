// codechi:test zut
use super::is_play_routes_file;

#[test]
fn matches_conf_routes_and_included_routes_files() {
    assert!(is_play_routes_file("conf/routes"));
    assert!(is_play_routes_file("modules/admin/conf/routes"));
    assert!(is_play_routes_file("conf/admin.routes"));
    assert!(!is_play_routes_file("src/routes"));
    assert!(!is_play_routes_file("conf/routes.ts"));
    assert!(!is_play_routes_file("myconf/routes"));
}
