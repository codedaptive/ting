// codechi:test zit
use super::nearest_existing_directory;
use crate::test_repo::TempDir;

#[test]
fn an_existing_directory_is_its_own_answer() {
    let tmp = TempDir::new("ned-self");
    assert_eq!(
        nearest_existing_directory(&tmp.path),
        Some(tmp.path.clone())
    );
}

#[test]
fn a_missing_path_walks_up_to_the_nearest_existing_ancestor() {
    let tmp = TempDir::new("ned-missing");
    assert_eq!(
        nearest_existing_directory(&tmp.join("no/such/dir")),
        Some(tmp.path.clone())
    );
}

#[test]
fn a_file_is_not_a_directory_so_its_parent_answers() {
    let tmp = TempDir::new("ned-file");
    std::fs::write(tmp.join("f.txt"), "x").unwrap();
    assert_eq!(
        nearest_existing_directory(&tmp.join("f.txt")),
        Some(tmp.path.clone())
    );
}
