// codechi:test rit
use ::tool_parse_check::handlers::xiu_imports::answer_imports;
use ::tool_support::checkpoint::{BudgetedSync, FreshBudget};
use serde_json::{json, Value};

use crate::xiu_c_fixture::{assert_hash, json_answer, RecordingFreshSync, Repo, SyncingFreshSync};

fn check(file: &str, imports: Value) {
    let repo = Repo::new();
    let args = json!({"file": file});
    let result = json_answer(answer_imports(
        &repo.project,
        args.as_object().unwrap(),
        None,
    ));
    assert_eq!(result["file"], file);
    assert_hash(&result["hash"]);
    assert_eq!(result["stale"], false);
    assert_eq!(result["imports"], imports);
    assert!(result["indexState"].is_array());
    assert!(result.get("completeness").is_none(), "{result}");
    assert!(result.get("staleFiles").is_none(), "{result}");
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

macro_rules! rows {
    ($(($name:ident, $file:expr, $imports:expr)),+ $(,)?) => {
        $(#[test] fn $name() { check($file, $imports); })+
    };
}
rows!(
    (
        zit_xiu_imports_rust,
        "imports.rs",
        json!([
            {"line":1,"text":"use a::{b::C, d::{E, F as G}, self};","names":["b::C","d::E","d::F as G","self"],"from":"a"},
            {"line":2,"text":"use regex;","names":["regex"],"from":""}
        ])
    ),
    (
        zit_xiu_imports_python,
        "pkg/mod.py",
        json!([
            {"line":1,"text":"from ..pkg import a, b as c","names":["a","b as c"],"from":"..pkg"},
            {"line":2,"text":"import a.b, c as d","names":["a.b","c as d"],"from":null}
        ])
    ),
);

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

#[test]
fn zit_xiu_imports_stale() {
    let repo = Repo::new();
    std::fs::write(repo.dir.path.join("pkg/mod.py"), "import changed\n").unwrap();
    let args = json!({"file":"pkg/mod.py"});
    let result = json_answer(answer_imports(
        &repo.project,
        args.as_object().unwrap(),
        None,
    ));
    assert_eq!(result["file"], "pkg/mod.py");
    assert_eq!(
        result["hash"],
        "6cd2496379a7718b033ab28a6587b1f6bacd9528746180da8c4bc8ae3d5aa8e8"
    );
    assert_eq!(result["stale"], true);
    assert_eq!(result["imports"], json!([]));
    assert!(result["indexState"].is_array());
    assert_eq!(
        result["files"],
        json!([{"file":"pkg/mod.py","hash":"6cd2496379a7718b033ab28a6587b1f6bacd9528746180da8c4bc8ae3d5aa8e8","stale":true}]),
        "{result}"
    );
    assert_stale(&result, "pkg/mod.py");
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
fn zit_xiu_imports_without_index_record() {
    let repo = Repo::new();
    std::fs::write(repo.dir.path.join("src/pending.rs"), "use a::b;\n").unwrap();
    let args = json!({"file":"src/pending.rs"});
    let response = answer_imports(&repo.project, args.as_object().unwrap(), None);
    let text = response.content[0].text.clone();
    let result = json_answer(response);
    assert_eq!(result["file"], "src/pending.rs");
    assert_hash(&result["hash"]);
    assert_eq!(result["stale"], true, "{result}");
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

#[test]
fn zit_xiu_imports_unindexed_on_disk() {
    let repo = Repo::new();
    std::fs::write(repo.dir.path.join("notes.txt"), "notes\n").unwrap();
    let args = json!({"file":"notes.txt"});
    let result = json_answer(answer_imports(
        &repo.project,
        args.as_object().unwrap(),
        None,
    ));
    assert_eq!(result["file"], "notes.txt");
    assert_hash(&result["hash"]);
    assert_eq!(result["stale"], false);
    assert_eq!(
        result["not_indexed"],
        ::tool_support::handlers::xiu::NOT_INDEXED
    );
    assert_eq!(
        result["files"],
        json!([{"file":"notes.txt","hash":result["hash"],"stale":false}]),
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
fn zit_xiu_imports_ignored_on_disk() {
    let repo = Repo::new();
    std::fs::write(repo.dir.path.join(".gitignore"), "ignored/\n").unwrap();
    std::fs::create_dir_all(repo.dir.path.join("ignored")).unwrap();
    std::fs::write(repo.dir.path.join("ignored/x.rs"), "use a::b;\n").unwrap();
    let args = json!({"file":"ignored/x.rs"});
    let result = json_answer(answer_imports(
        &repo.project,
        args.as_object().unwrap(),
        None,
    ));
    assert_eq!(result["file"], "ignored/x.rs");
    assert_hash(&result["hash"]);
    assert_eq!(result["stale"], false, "{result}");
    assert_eq!(
        result["not_indexed"],
        ::tool_support::handlers::xiu::NOT_INDEXED
    );
    assert_eq!(result["imports"], json!([]));
    assert_eq!(
        result["files"],
        json!([{"file":"ignored/x.rs","hash":result["hash"],"stale":false}]),
        "{result}"
    );
}

fn assert_unsupported(result: &Value) {
    assert_eq!(
        result["unsupported"], "not supported for javascript yet",
        "{result}"
    );
    assert!(result["indexState"].is_array(), "{result}");
    assert_eq!(result.as_object().unwrap().len(), 2, "{result}");
}

#[test]
fn zit_xiu_imports_unsupported() {
    let repo = Repo::new();
    let args = json!({"file":"other.js"});
    let result = json_answer(answer_imports(
        &repo.project,
        args.as_object().unwrap(),
        None,
    ));
    assert_unsupported(&result);
}

#[test]
fn zit_xiu_imports_unsupported_stale_skips_sync() {
    let repo = Repo::new();
    std::fs::write(
        repo.dir.path.join("other.js"),
        "export function changed() {}\n",
    )
    .unwrap();
    let sync = RecordingFreshSync::default();
    let args = json!({"file":"other.js"});
    let result = json_answer(answer_imports(
        &repo.project,
        args.as_object().unwrap(),
        Some(BudgetedSync {
            sync: &sync,
            budget: FreshBudget::start(30_000),
        }),
    ));
    assert!(sync.0.lock().unwrap().is_empty());
    assert_unsupported(&result);
}

fn assert_missing(result: &Value, file: &str, stale: bool) {
    assert_eq!(result["file"], file, "{result}");
    assert_eq!(result.get("hash"), Some(&Value::Null), "{result}");
    assert_eq!(result["stale"], stale, "{result}");
    assert_eq!(result["imports"], json!([]), "{result}");
    assert!(result["indexState"].is_array(), "{result}");
    assert!(result.get("files").is_none(), "{result}");
}

#[test]
fn zit_xiu_imports_deleted_synced() {
    let repo = Repo::new();
    std::fs::remove_file(repo.dir.path.join("src/orphan.rs")).unwrap();
    let sync = SyncingFreshSync::default();
    let args = json!({"file":"src/orphan.rs"});
    let result = json_answer(answer_imports(
        &repo.project,
        args.as_object().unwrap(),
        Some(BudgetedSync {
            sync: &sync,
            budget: FreshBudget::start(30_000),
        }),
    ));
    assert!(sync.0.lock().unwrap().contains(&repo.dir.path));
    assert_missing(&result, "src/orphan.rs", false);
    assert!(result.get("completeness").is_none(), "{result}");
    assert!(result.get("staleFiles").is_none(), "{result}");
}

#[test]
fn zit_xiu_imports_deleted_sync_incomplete() {
    let repo = Repo::new();
    std::fs::remove_file(repo.dir.path.join("src/orphan.rs")).unwrap();
    let sync = RecordingFreshSync::default();
    let args = json!({"file":"src/orphan.rs"});
    let result = json_answer(answer_imports(
        &repo.project,
        args.as_object().unwrap(),
        Some(BudgetedSync {
            sync: &sync,
            budget: FreshBudget::start(30_000),
        }),
    ));
    assert!(!sync.0.lock().unwrap().is_empty());
    assert_missing(&result, "src/orphan.rs", true);
    assert_stale(&result, "src/orphan.rs");
}

#[test]
fn zit_xiu_imports_held_ignored_deleted() {
    let repo = Repo::new();
    std::fs::write(repo.dir.path.join(".gitignore"), "src/orphan.rs\n").unwrap();
    std::fs::remove_file(repo.dir.path.join("src/orphan.rs")).unwrap();
    let sync = RecordingFreshSync::default();
    let args = json!({"file":"src/orphan.rs"});
    let result = json_answer(answer_imports(
        &repo.project,
        args.as_object().unwrap(),
        Some(BudgetedSync {
            sync: &sync,
            budget: FreshBudget::start(30_000),
        }),
    ));
    assert_eq!(*sync.0.lock().unwrap(), vec![repo.dir.path.clone()]);
    assert_missing(&result, "src/orphan.rs", true);
    assert!(result.get("not_indexed").is_none(), "{result}");
    assert_stale(&result, "src/orphan.rs");
}

fn check_never_existing(file: &str, not_indexed: bool, ignored: bool) {
    let repo = Repo::new();
    if ignored {
        std::fs::write(repo.dir.path.join(".gitignore"), "ignored/\n").unwrap();
    }
    let args = json!({"file":file});
    let result = json_answer(answer_imports(
        &repo.project,
        args.as_object().unwrap(),
        None,
    ));
    assert_missing(&result, file, false);
    if not_indexed {
        assert_eq!(
            result["not_indexed"],
            ::tool_support::handlers::xiu::NOT_INDEXED
        );
    } else {
        assert!(result.get("not_indexed").is_none(), "{result}");
    }
}

macro_rules! missing_rows {
    ($(($name:ident, $file:expr, $not_indexed:expr, $ignored:expr)),+ $(,)?) => {
        $(#[test] fn $name() { check_never_existing($file, $not_indexed, $ignored); })+
    };
}
missing_rows!(
    (
        zit_xiu_imports_never_existing_rust,
        "src/never.rs",
        false,
        false
    ),
    (
        zit_xiu_imports_never_existing_python,
        "pkg/never.py",
        false,
        false
    ),
    (
        zit_xiu_imports_never_existing_unindexed,
        "notes.txt",
        true,
        false
    ),
    (
        zit_xiu_imports_ignored_missing_rust,
        "ignored/never.rs",
        true,
        true
    ),
    (
        zit_xiu_imports_ignored_missing_python,
        "ignored/never.py",
        true,
        true
    ),
);

#[test]
fn zit_xiu_imports_never_existing_unsupported() {
    let repo = Repo::new();
    let args = json!({"file":"src/never.js"});
    let result = json_answer(answer_imports(
        &repo.project,
        args.as_object().unwrap(),
        None,
    ));
    assert_unsupported(&result);
}

#[test]
fn zit_xiu_imports_outside_root() {
    let repo = Repo::new();
    let args = json!({"file":"../outside.rs"});
    let result = json_answer(answer_imports(
        &repo.project,
        args.as_object().unwrap(),
        None,
    ));
    assert!(
        result["not_found"].as_str().is_some_and(|s| !s.is_empty()),
        "{result}"
    );
    assert_eq!(result["imports"], json!([]));
    assert!(result.get("hash").is_none(), "{result}");
    assert!(result.get("files").is_none(), "{result}");
}
