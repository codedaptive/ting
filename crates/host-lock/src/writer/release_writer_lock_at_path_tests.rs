// codechi:test zit
use super::release_writer_lock_at_path;
use ::store::location::DEFAULT_INDEX_DIR;
use super::test_project::project;

fn ours() -> String {
    format!(
        "{{\"pid\":{},\"mode\":\"builder\",\"startedAt\":1}}\n",
        std::process::id()
    )
}

#[test]
fn selected_db_removes_the_exact_path_when_its_record_is_ours() {
    let (_tmp, root) = project("selected-release-ours", "p");
    let pid_path = root.join("data/writer.pid");
    std::fs::create_dir_all(pid_path.parent().unwrap()).unwrap();
    std::fs::write(&pid_path, ours()).unwrap();
    release_writer_lock_at_path(&pid_path);
    assert!(!pid_path.exists());
}

#[test]
fn selected_db_keeps_a_record_that_is_not_ours_and_ignores_a_missing_path() {
    let (_tmp, root) = project("selected-release-kept", "p");
    let pid_path = root.join("data/writer.pid");
    std::fs::create_dir_all(pid_path.parent().unwrap()).unwrap();
    for raw in ["{\"pid\": 1, \"mode\": \"builder\"}", "broken"] {
        std::fs::write(&pid_path, raw).unwrap();
        release_writer_lock_at_path(&pid_path);
        assert_eq!(std::fs::read_to_string(&pid_path).unwrap(), raw);
    }
    std::fs::remove_file(&pid_path).unwrap();
    release_writer_lock_at_path(&pid_path);
    assert!(!pid_path.exists());
}

#[test]
fn selected_db_never_removes_the_default_lock_of_the_same_project() {
    let (_tmp, root) = project("selected-release-default", "p");
    let default_path = root.join(DEFAULT_INDEX_DIR).join("writer.pid");
    let pid_path = root.join("data/writer.pid");
    std::fs::create_dir_all(pid_path.parent().unwrap()).unwrap();
    std::fs::write(&default_path, ours()).unwrap();
    std::fs::write(&pid_path, ours()).unwrap();
    release_writer_lock_at_path(&pid_path);
    assert!(!pid_path.exists());
    assert_eq!(std::fs::read_to_string(&default_path).unwrap(), ours());
}
