use super::*;

pub(super) fn rit_tools_status_changes_a_nested_project_path_measures_the_whole_index_root() {
    let repo = IndexedRepo::new(
        "status-changes-nested",
        &[
            ("src/lib.rs", "pub fn lib() {}\n"),
            ("tool.py", "def tool():\n    return 1\n"),
            ("old.py", "def old():\n    return 2\n"),
        ],
    );
    write(repo.root(), "tool.py", "def tool():\n    return 3\n");
    write(repo.root(), "root_a.py", "def root_a():\n    return 4\n");
    write(repo.root(), "root_b.py", "def root_b():\n    return 5\n");
    std::fs::remove_file(repo.root().join("old.py")).unwrap();
    let _status = status_calls();
    let result = status_from(&repo, &repo.root().join("src"), json!({}));
    let text = &result.content[0].text;
    assert!(!result.is_error, "{text}");
    assert!(text.contains("\n**Changes since index:** 2 added, 1 modified, 1 removed\n"), "{text}");
    assert_eq!(repo.projects.roots(), [repo.root().to_path_buf()]);
}

pub(super) fn rit_tools_status_changes_forged_arguments_cannot_redirect_the_measurement() {
    let repo = IndexedRepo::new("status-changes-forged", &[("src/lib.rs", "pub fn lib() {}\n")]);
    let decoy = TempDir::new("status-changes-decoy");
    write(repo.root(), "src/extra.rs", "pub fn extra() {}\n");
    let decoy_text = decoy.path.display().to_string();
    let _status = status_calls();
    let result = status_from(
        &repo,
        repo.root(),
        json!({"root": decoy_text, "projectPath": decoy_text, "db": decoy_text}),
    );
    let text = &result.content[0].text;
    assert!(!result.is_error, "{text}");
    assert!(text.contains("\n**Changes since index:** 1 added, 0 modified, 0 removed\n"), "{text}");
    assert_eq!(repo.projects.roots(), [repo.root().to_path_buf()]);
}
