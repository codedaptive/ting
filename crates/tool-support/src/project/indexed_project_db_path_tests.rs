// codechi:test rit
use ::shared::Language;
use ::store::location::database_path;

use super::test_project::TestProject;

#[test]
fn is_the_roots_index_file() {
    let project = TestProject::new("db-path", &[("a.rs", Language::Rust, 1)], false);
    assert_eq!(project.open().db_path(), database_path(project.root()));
}
