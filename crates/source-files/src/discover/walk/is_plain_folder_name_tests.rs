// codechi:test zut
use crate::discover::walk::is_plain_folder_name;

#[test]
fn is_one_folder_name_and_never_a_path() {
    let rows = [(".idx", true), ("a/b", false), ("a\\b", false), (".", false), ("..", false), ("", false)];
    for (folder, expected) in rows {
        assert_eq!(is_plain_folder_name(folder), expected, "folder {folder:?}");
    }
}
