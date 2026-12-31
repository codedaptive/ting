// codechi:test zut
use crate::discover::is_index_folder;

#[test]
fn skips_the_given_folder_and_always_the_ccting_and_codegraph_folders() {
    let rows = [
        (".ccting", ".ccting", true),
        (".ccting-wsl", ".ccting", true),
        (".ccting", ".idx", true),
        (".ccting-wsl", ".idx", true),
        (".cctingx", ".ccting", false),
        ("ccting", ".ccting", false),
        (".codegraph", ".ccting", true),
        (".codegraph-wsl", ".ccting", true),
        (".idx", ".idx", true),
        (".idx", ".ccting", false),
        (".codegraph", ".idx", true),
        ("codegraph", ".ccting", false),
        (".codegraphx", ".ccting", false),
        ("a/b", "a/b", false),
        ("a\\b", "a\\b", false),
        (".", ".", false),
        ("..", "..", false),
        ("", "", false),
    ];
    for (name, folder, expected) in rows {
        assert_eq!(is_index_folder(name, folder), expected, "name {name:?}, folder {folder:?}");
    }
}

#[test]
fn is_reachable_as_a_public_extract_item() {
    assert!(crate::is_index_folder(".idx", ".idx"));
    assert!(!crate::is_index_folder("src", ".ccting"));
}
