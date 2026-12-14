use crate::xiu_c_fixture::{assert_hash, json_answer, Repo};
use crate::xiu_module_path::assert_fresh;
use ::tool_parse_check_paths::xiu_module_path::answer_module_path;
use serde_json::{json, Value};

fn check_ignored(file: &str, on_disk: bool) {
    let mut repo = Repo::new();
    std::fs::write(repo.dir.join(".gitignore"), "ignored/\n").unwrap();
    repo.project.put(".gitignore", "ignored/\n");
    if on_disk {
        std::fs::create_dir_all(repo.dir.path.join("ignored")).unwrap();
        std::fs::write(repo.dir.join(file), "pub fn x() {}\n").unwrap();
        repo.project.put(file, "pub fn x() {}\n");
    }
    let args = json!({"file":file, "language":"rust"});
    let result = json_answer(answer_module_path(&repo.project, args.as_object().unwrap(), None));
    assert_eq!(result["file"], file);
    assert_eq!(result["language"], "rust");
    assert!(result.get("module_path").is_some(), "{result}");
    assert_eq!(result["not_indexed"], ::tool_support_xiu::NOT_INDEXED);
    assert_fresh(&result);
    if on_disk {
        assert_hash(&result["hash"]);
        assert_eq!(
            result["files"],
            json!([{"file":file,"hash":result["hash"],"stale":false}]),
            "{result}"
        );
    } else {
        assert_eq!(result.get("hash"), Some(&Value::Null), "{result}");
        assert!(result.get("files").is_none(), "{result}");
    }
}

#[test]
fn ignored_paths_are_not_indexed_and_only_files_on_disk_have_a_hash() {
    check_ignored("ignored/new.rs", false);
    check_ignored("ignored/x.rs", true);
}

#[test]
fn zit_xiu_module_path_outside_root() {
    let repo = Repo::new();
    let args = json!({"file":"../outside.rs", "language":"rust"});
    let result = json_answer(answer_module_path(&repo.project, args.as_object().unwrap(), None));
    assert!(result["not_found"].as_str().is_some_and(|s| !s.is_empty()), "{result}");
    assert!(result.get("files").is_none(), "{result}");
}

#[test]
fn zit_xiu_module_path_unsupported() {
    let repo = Repo::new();
    let args = json!({"file":"other.js", "language":"go"});
    let result = json_answer(answer_module_path(&repo.project, args.as_object().unwrap(), None));
    assert_eq!(result["unsupported"], "not supported for go yet");
    assert!(result["indexState"].is_array(), "{result}");
    assert_eq!(result.as_object().unwrap().len(), 2, "{result}");
}
