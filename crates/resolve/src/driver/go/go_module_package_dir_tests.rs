// codechi:test zit
use super::{go_module_package_dir, GoModule};

#[test]
fn package_path_is_relative_to_module_root() {
    // Fork go-module.ts:77-81.
    let root = GoModule { module_path: "example.com/app".into(), root_dir: "".into() };
    let server = GoModule { module_path: "example.com/server".into(), root_dir: "server".into() };
    assert_eq!(go_module_package_dir("example.com/app", &root), ".");
    assert_eq!(go_module_package_dir("example.com/app/middleware", &root), "middleware");
    assert_eq!(go_module_package_dir("example.com/server/x", &server), "server/x");
}
