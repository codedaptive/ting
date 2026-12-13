use ::tool_parse_check_paths::xiu_module_path::answer_module_path;
use serde_json::{json, Value};

use crate::xiu_c_fixture::{assert_hash, json_answer, Repo};

pub(super) fn assert_fresh(result: &Value) {
    assert!(result.get("completeness").is_none(), "{result}");
    assert!(result.get("staleFiles").is_none(), "{result}");
}

pub(super) fn assert_stale(result: &Value, file: &str) {
    assert_eq!(result["completeness"]["complete"], false, "{result}");
    assert!(
        result["completeness"]["reasons"]
            .as_array()
            .unwrap()
            .iter()
            .any(|reason| reason["kind"] == "stale"),
        "{result}"
    );
    assert_eq!(result["staleFiles"], json!([file]), "{result}");
}

fn check(repo: &Repo, file: &str, language: &str, path: Value, crate_name: Value, parent: Value, on_disk: bool) {
    let args = json!({"file": file, "language": language});
    let result = json_answer(answer_module_path(&repo.project, args.as_object().unwrap(), None));
    assert_eq!(result["file"], file);
    assert_eq!(result["language"], language);
    assert_eq!(result["module_path"], path, "{result}");
    assert_eq!(result["crate"], crate_name);
    assert_eq!(result["parent"], parent);
    assert!(result["indexState"].is_array());
    assert_fresh(&result);
    if on_disk {
        assert_hash(&result["hash"]);
        assert_eq!(
            result["files"],
            json!([{"file":file,"hash":result["hash"],"stale":false}]),
            "{result}"
        );
        assert_eq!(
            result
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .take_while(|key| !matches!(*key, "completeness" | "indexState" | "staleFiles"))
                .last(),
            Some("files")
        );
    } else {
        assert_eq!(result["hash"], Value::Null);
        assert!(result.get("files").is_none(), "{result}");
    }
}

#[test]
fn rust_uses_the_library_or_binary_root_and_infers_parents_for_new_files() {
    let repo = Repo::new();
    for (file, path, krate, parent, exists) in [
        ("src/lib.rs", "crate", Some("my_lib"), None, true),
        ("src/a/b.rs", "crate::a::b", Some("my_lib"), Some("src/a.rs"), true),
        ("src/cli.rs", "crate::cli", None, Some("src/main.rs"), true),
        ("src/a/new.rs", "crate::a::new", Some("my_lib"), Some("src/a.rs"), false),
        (
            "src/new_top.rs",
            "crate::new_top",
            Some("my_lib"),
            Some("src/lib.rs"),
            false,
        ),
    ] {
        check(&repo, file, "rust", json!(path), json!(krate), json!(parent), exists);
    }
}

#[test]
fn python_uses_the_package_name_for_its_initializer() {
    let repo = Repo::new();
    for (file, name) in [("pkg/mod.py", "pkg.mod"), ("pkg/__init__.py", "pkg")] {
        check(&repo, file, "python", json!(name), Value::Null, Value::Null, true);
    }
}

fn check_not_found(file: &str, language: &str) {
    let repo = Repo::new();
    let args = json!({"file": file, "language": language});
    let result = json_answer(answer_module_path(&repo.project, args.as_object().unwrap(), None));
    assert_eq!(result["module_path"], Value::Null);
    assert_fresh(&result);
    assert!(result["not_found"].as_str().is_some_and(|s| !s.is_empty()), "{result}");
    assert!(result["indexState"].is_array());
    assert_hash(&result["hash"]);
    assert_eq!(
        result["files"],
        json!([{"file":file,"hash":result["hash"],"stale":false}]),
        "{result}"
    );
    assert_eq!(
        result
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .take_while(|key| !matches!(*key, "completeness" | "indexState" | "staleFiles"))
            .last(),
        Some("files")
    );
}

#[test]
fn zit_xiu_module_path_orphan() {
    check_not_found("src/orphan.rs", "rust");
}
#[test]
fn zit_xiu_module_path_wrong_language() {
    check_not_found("pkg/mod.py", "rust");
}
