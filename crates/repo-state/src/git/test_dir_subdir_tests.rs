// codechi:test rit
use super::temp_dir;

#[test]
fn a_project_path_keeps_its_parent_and_sibling_store_until_drop() {
    let parent;
    {
        let dir = temp_dir("cleanup-project");
        parent = dir.to_path_buf();
        std::fs::create_dir(dir.join("project")).unwrap();
        std::fs::write(dir.join("index.db"), "store beside project").unwrap();
        let project = dir.subdir("project");
        assert!(project.is_dir());
        assert_eq!(project.to_path_buf(), parent.join("project"));
        assert!(parent.join("index.db").is_file());
    }
    let _cleanup = ::shared::test_support::TempDir { path: parent.clone() };
    assert!(!parent.exists(), "parent scratch tree must be owned, not only the project path");
}
