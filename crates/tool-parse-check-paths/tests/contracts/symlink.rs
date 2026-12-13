#[cfg(unix)]
#[test]
fn imports_use_the_index_key_under_a_symlinked_root() {
    use crate::xiu_c_fixture::{json_answer, Repo};
    use tool_parse_check_paths::xiu_imports::answer_imports;
    let repo = Repo::new();
    let tmp = shared::test_support::TempDir::new("imports-link");
    let link = tmp.join("link");
    std::os::unix::fs::symlink(&repo.dir.path, &link).unwrap();
    let project = tool_support::project::IndexedProject::open(&link).unwrap();
    let args = serde_json::json!({"file": "imports.rs"});
    let result = json_answer(answer_imports(&project, args.as_object().unwrap(), None));
    assert_eq!(result["file"], "imports.rs");
    assert_eq!(result["imports"][1]["text"], "use regex;");
    assert_eq!(result["stale"], false);
}
