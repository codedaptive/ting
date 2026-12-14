#[test]
fn imports_use_the_index_key_under_a_symlinked_root() {
    use crate::xiu_c_fixture::{json_answer, Repo};
    use tool_parse_check_paths::xiu_imports::answer_imports;
    let mut repo = Repo::new();
    repo.project.sources.symlink("/alias", &repo.project.root);
    repo.project.root = "/alias".into();
    let args = serde_json::json!({"file": "imports.rs"});
    let result = json_answer(answer_imports(&repo.project, args.as_object().unwrap(), None));
    assert_eq!(result["file"], "imports.rs");
    assert_eq!(result["imports"][1]["text"], "use regex;");
    assert_eq!(result["stale"], false);
}
