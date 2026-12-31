// codechi:test zut
//! Fork `dart-libraries.ts:402-405`: `parentDir`.

use super::parent_dir::parent_dir;

#[test]
fn dart_parent_of_a_nested_file_is_its_directory() {
    assert_eq!(parent_dir("lib/src/a.dart"), "lib/src");
}

#[test]
fn dart_parent_of_a_root_file_is_empty() {
    assert_eq!(parent_dir("a.dart"), "");
}
