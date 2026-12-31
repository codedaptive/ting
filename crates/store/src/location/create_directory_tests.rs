// codechi:test zit
//! Creation reuses incomplete directories and leaves databases and custom ignores alone.

use super::{create_directory, database_path, index_dir};
use crate::test_dir::TestDir;

#[test]
fn creates_the_directory_and_gitignore_but_not_a_database() {
    let root = TestDir::new("create-directory");
    create_directory(root.path()).unwrap();
    let dir = index_dir(root.path());
    assert!(dir.is_dir());
    let text = std::fs::read_to_string(dir.join(".gitignore")).unwrap();
    assert!(text.lines().any(|line| line == "*"));
    assert!(!database_path(root.path()).exists());
    create_directory(root.path()).unwrap();
}

#[test]
fn incomplete_directories_are_reusable_and_ignore_writes_are_best_effort() {
    let root = TestDir::new("create-incomplete");
    let dir = index_dir(root.path());
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(database_path(root.path()), b"").unwrap();
    let ignore = dir.join(".gitignore");
    std::fs::write(&ignore, "# personal\n*.db\n").unwrap();
    create_directory(root.path()).unwrap();
    assert_eq!(
        std::fs::read_to_string(&ignore).unwrap(),
        "# personal\n*.db\n"
    );
    std::fs::remove_file(&ignore).unwrap();
    std::fs::create_dir(&ignore).unwrap();
    create_directory(root.path()).unwrap();
    assert!(ignore.is_dir());
}

mod integration {
    use super::super::{create_directory, database_path, index_dir};
    use crate::test_dir::TestDir;
    use crate::Store;

    #[test]
    fn zit_refuses_initialized_projects_before_touching_the_gitignore() {
        let root = TestDir::new("create-refuse");
        let store = Store::open_writer(&database_path(root.path())).unwrap();
        let ignore = index_dir(root.path()).join(".gitignore");
        let error = create_directory(root.path()).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(
            error.to_string(),
            format!("Ting already initialized in {}", root.path().display())
        );
        assert!(!ignore.exists());
        drop(store);
    }
}
