// codechi:test rit
use super::test_project::project;
use super::read_index_identity;
#[cfg(unix)]
use super::read_index_identity_at_database;
#[cfg(unix)]
use ::shared::test_repo::TempDir;
use ::store::location::database_path_in;

#[test]
fn reads_the_folder_and_database_identities_and_the_link_count() {
    let (tmp, root) = project("index-id", "p");
    let id = read_index_identity(&root).unwrap();
    assert_ne!(id.dir_id, id.db_id);
    assert_eq!(id.db_links, 1);
    std::fs::hard_link(database_path_in(&root, None), tmp.join("second-name")).unwrap();
    assert_eq!(read_index_identity(&root).unwrap().db_links, 2);
    std::fs::remove_file(database_path_in(&root, None)).unwrap();
    assert_eq!(read_index_identity(&root), None);
}

#[cfg(unix)]
#[test]
fn reads_the_store_s_default_database_and_not_the_fork_s_file() {
    let (_tmp, root) = project("index-id-default", "p");
    let expected = read_index_identity_at_database(&database_path_in(&root, None));
    assert!(expected.is_some());
    assert_eq!(read_index_identity(&root), expected);
    let fork = TempDir::new("index-id-fork-file");
    std::fs::create_dir_all(fork.join(".codegraph")).unwrap();
    std::fs::write(fork.join(".codegraph/codegraph.db"), "db").unwrap();
    assert_eq!(read_index_identity(&fork.path), None);
}
