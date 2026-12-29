// codechi:test rit
use ::tool_parse_check::handlers::xiu_module_path::answer_module_path;
use ::tool_support::checkpoint::{BudgetedSync, FreshBudget};
use serde_json::{json, Value};

use crate::xiu_c_fixture::{assert_hash, json_answer, RecordingFreshSync, Repo, SyncingFreshSync};

fn assert_fresh(result: &Value) {
    assert!(result.get("completeness").is_none(), "{result}");
    assert!(result.get("staleFiles").is_none(), "{result}");
}

fn assert_stale(result: &Value, file: &str) {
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

fn check(file: &str, language: &str, path: Value, crate_name: Value, parent: Value, on_disk: bool) {
    let repo = Repo::new();
    let args = json!({"file": file, "language": language});
    let result = json_answer(answer_module_path(
        &repo.project,
        args.as_object().unwrap(),
        None,
    ));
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

macro_rules! rows {
    ($(($name:ident, $file:expr, $language:expr, $path:expr, $krate:tt, $parent:tt, $disk:expr)),+ $(,)?) => {
        $(#[test] fn $name() { check($file, $language, json!($path), json!($krate), json!($parent), $disk); })+
    };
}

rows!(
    (
        zit_xiu_module_path_library_root,
        "src/lib.rs",
        "rust",
        "crate",
        "my_lib",
        null,
        true
    ),
    (
        zit_xiu_module_path_nested,
        "src/a/b.rs",
        "rust",
        "crate::a::b",
        "my_lib",
        "src/a.rs",
        true
    ),
    (
        zit_xiu_module_path_binary,
        "src/cli.rs",
        "rust",
        "crate::cli",
        null,
        "src/main.rs",
        true
    ),
    (
        zit_xiu_module_path_new_nested,
        "src/a/new.rs",
        "rust",
        "crate::a::new",
        "my_lib",
        "src/a.rs",
        false
    ),
    (
        zit_xiu_module_path_new_top,
        "src/new_top.rs",
        "rust",
        "crate::new_top",
        "my_lib",
        "src/lib.rs",
        false
    ),
    (
        zit_xiu_module_path_python_module,
        "pkg/mod.py",
        "python",
        "pkg.mod",
        null,
        null,
        true
    ),
    (
        zit_xiu_module_path_python_package,
        "pkg/__init__.py",
        "python",
        "pkg",
        null,
        null,
        true
    ),
);

fn check_not_found(file: &str, language: &str) {
    let repo = Repo::new();
    let args = json!({"file": file, "language": language});
    let result = json_answer(answer_module_path(
        &repo.project,
        args.as_object().unwrap(),
        None,
    ));
    assert_eq!(result["module_path"], Value::Null);
    assert_fresh(&result);
    assert!(
        result["not_found"].as_str().is_some_and(|s| !s.is_empty()),
        "{result}"
    );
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
#[test]
fn zit_xiu_module_path_stale() {
    let repo = Repo::new();
    std::fs::write(repo.dir.path.join("src/a/b.rs"), "pub fn changed() {}\n").unwrap();
    let args = json!({"file":"src/a/b.rs", "language":"rust"});
    let result = json_answer(answer_module_path(
        &repo.project,
        args.as_object().unwrap(),
        None,
    ));
    assert_hash(&result["hash"]);
    assert_eq!(
        result["files"],
        json!([{"file":"src/a/b.rs","hash":result["hash"],"stale":true}]),
        "{result}"
    );
    assert_stale(&result, "src/a/b.rs");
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
fn zit_xiu_module_path_without_index_record() {
    let repo = Repo::new();
    std::fs::write(
        repo.dir.path.join("src/pending.rs"),
        "pub fn pending() {}\n",
    )
    .unwrap();
    let args = json!({"file":"src/pending.rs", "language":"rust"});
    let response = answer_module_path(&repo.project, args.as_object().unwrap(), None);
    let text = response.content[0].text.clone();
    let result = json_answer(response);
    assert_hash(&result["hash"]);
    assert_eq!(
        result["files"],
        json!([{"file":"src/pending.rs","hash":result["hash"],"stale":true}]),
        "{result}"
    );
    assert_stale(&result, "src/pending.rs");
    assert!(
        text.find("\"completeness\"").unwrap() < text.find("\"indexState\"").unwrap(),
        "{text}"
    );
}

macro_rules! stale_sync_rows {
    ($(($name:ident, $sync:ty, $stale:expr)),+ $(,)?) => {
        $(#[test] fn $name() {
            let repo = Repo::new();
            std::fs::write(repo.dir.path.join("src/a/b.rs"), "pub fn changed() {}\n").unwrap();
            let sync = <$sync>::default();
            let args = json!({"file":"src/a/b.rs", "language":"rust"});
            let result = json_answer(answer_module_path(&repo.project, args.as_object().unwrap(), Some(BudgetedSync { sync: &sync, budget: FreshBudget::start(30_000) })));
            assert_eq!(*sync.0.lock().unwrap(), vec![repo.dir.path.clone()]);
            assert_eq!(result["hash"], "51cb778f1212bb990b9f934d0d7c1195703f226d0353e8a42e9b750887588368");
            assert_eq!(result["files"], json!([{"file":"src/a/b.rs","hash":result["hash"],"stale":$stale}]), "{result}");
            if $stale { assert_stale(&result, "src/a/b.rs"); } else { assert_fresh(&result); }
        })+
    };
}

stale_sync_rows!(
    (zit_xiu_module_path_stale_synced, SyncingFreshSync, false),
    (
        zit_xiu_module_path_stale_sync_incomplete,
        RecordingFreshSync,
        true
    ),
);

#[test]
fn zit_xiu_module_path_deleted_sync_incomplete() {
    let repo = Repo::new();
    std::fs::remove_file(repo.dir.path.join("src/orphan.rs")).unwrap();
    let sync = RecordingFreshSync::default();
    let args = json!({"file":"src/orphan.rs", "language":"rust"});
    let result = json_answer(answer_module_path(
        &repo.project,
        args.as_object().unwrap(),
        Some(BudgetedSync {
            sync: &sync,
            budget: FreshBudget::start(30_000),
        }),
    ));
    assert_eq!(*sync.0.lock().unwrap(), vec![repo.dir.path.clone()]);
    assert_eq!(result.get("hash"), Some(&Value::Null), "{result}");
    assert_stale(&result, "src/orphan.rs");
}

fn check_ignored(file: &str, on_disk: bool) {
    let repo = Repo::new();
    std::fs::write(repo.dir.path.join(".gitignore"), "ignored/\n").unwrap();
    if on_disk {
        std::fs::create_dir_all(repo.dir.path.join("ignored")).unwrap();
        std::fs::write(repo.dir.path.join(file), "pub fn x() {}\n").unwrap();
    }
    let args = json!({"file":file, "language":"rust"});
    let result = json_answer(answer_module_path(
        &repo.project,
        args.as_object().unwrap(),
        None,
    ));
    assert_eq!(result["file"], file);
    assert_eq!(result["language"], "rust");
    assert_eq!(result.get("module_path"), Some(&Value::Null), "{result}");
    assert!(
        result["not_found"]
            .as_str()
            .is_some_and(|s| s.contains(file)),
        "{result}"
    );
    assert_eq!(
        result["not_indexed"],
        ::tool_support::handlers::xiu::NOT_INDEXED
    );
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

macro_rules! ignored_rows {
    ($(($name:ident, $file:expr, $on_disk:expr)),+ $(,)?) => {
        $(#[test] fn $name() { check_ignored($file, $on_disk); })+
    };
}
ignored_rows!(
    (zit_xiu_module_path_ignored_missing, "ignored/new.rs", false),
    (zit_xiu_module_path_ignored_on_disk, "ignored/x.rs", true),
);

#[test]
fn zit_xiu_module_path_outside_root() {
    let repo = Repo::new();
    let args = json!({"file":"../outside.rs", "language":"rust"});
    let result = json_answer(answer_module_path(
        &repo.project,
        args.as_object().unwrap(),
        None,
    ));
    assert!(
        result["not_found"].as_str().is_some_and(|s| !s.is_empty()),
        "{result}"
    );
    assert!(result.get("files").is_none(), "{result}");
}

#[test]
fn zit_xiu_module_path_unsupported() {
    let repo = Repo::new();
    let args = json!({"file":"other.js", "language":"go"});
    let result = json_answer(answer_module_path(
        &repo.project,
        args.as_object().unwrap(),
        None,
    ));
    assert_eq!(result["unsupported"], "not supported for go yet");
    assert!(result["indexState"].is_array(), "{result}");
    assert_eq!(result.as_object().unwrap().len(), 2, "{result}");
}
