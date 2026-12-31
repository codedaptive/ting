// codechi:test zut
use super::go_package_dir;

#[test]
fn package_directory_is_posix_dirname() {
    // Fork name-matcher.ts:25847-25849.
    assert_eq!(go_package_dir("mux.go"), ".");
    assert_eq!(go_package_dir("middleware/compress.go"), "middleware");
    assert_eq!(go_package_dir("middleware\\nested\\compress.go"), "middleware/nested");
}
