// codechi:test zut
use super::go_dir_of;

#[test]
fn root_is_empty_and_nested_paths_keep_their_directory() {
    // Fork index.ts:4850-4853.
    assert_eq!(go_dir_of("mux.go"), "");
    assert_eq!(go_dir_of("server"), "");
    assert_eq!(go_dir_of("/go.mod"), "");
    assert_eq!(go_dir_of("server/x/y"), "server/x");
    assert_eq!(go_dir_of("server\\a.go"), "server");
}
