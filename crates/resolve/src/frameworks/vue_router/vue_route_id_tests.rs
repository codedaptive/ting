// codechi:test zut
use super::vue_route_id::vue_route_id;

// Fork vue-router.ts:215-218.
#[test]
fn zut_route_id_includes_file_line_path_and_vue_marker() {
    assert_eq!(vue_route_id("src/router/index.ts", 14, "/admin/users"), "route:src/router/index.ts:14:/admin/users:vue");
}
