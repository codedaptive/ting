use crate::xiu_c_fixture::{json_answer, RecordingFreshSync, Repo, SyncingFreshSync};
use ::tool_parse_check_paths::xiu_imports::answer_imports;
use serde_json::{json, Value};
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

fn assert_unsupported(result: &Value) {
    assert_eq!(result["unsupported"], "not supported for javascript yet", "{result}");
    assert!(result["indexState"].is_array(), "{result}");
    assert_eq!(result.as_object().unwrap().len(), 2, "{result}");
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
    let sync = SyncingFreshSync(Default::default(), &repo.project);
    let args = json!({"file":"src/orphan.rs"});
    let result = json_answer(answer_imports(&repo.project, args.as_object().unwrap(), Some(&sync)));
    assert!(sync.0.lock().unwrap().contains(&repo.dir.path));
    tool_protocol::contracts::fresh_sync::immediate(&SyncingFreshSync(Default::default(), &repo.project), &repo.dir.path, Ok(0));
    tool_protocol::contracts::fresh_sync::immediate(&RecordingFreshSync::default(), &repo.dir.path, Ok(0));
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
    let result = json_answer(answer_imports(&repo.project, args.as_object().unwrap(), Some(&sync)));
    assert!(!sync.0.lock().unwrap().is_empty());
    assert_missing(&result, "src/orphan.rs", true);
    assert_stale(&result, "src/orphan.rs");
}

#[test]
fn zit_xiu_imports_held_ignored_deleted() {
    let mut repo = Repo::new();
    std::fs::write(repo.dir.join(".gitignore"), "src/orphan.rs\n").unwrap();
    repo.project.put(".gitignore", "src/orphan.rs\n");
    std::fs::remove_file(repo.dir.path.join("src/orphan.rs")).unwrap();
    let sync = RecordingFreshSync::default();
    let args = json!({"file":"src/orphan.rs"});
    let result = json_answer(answer_imports(&repo.project, args.as_object().unwrap(), Some(&sync)));
    assert_eq!(*sync.0.lock().unwrap(), vec![repo.dir.path.clone()]);
    assert_missing(&result, "src/orphan.rs", true);
    assert!(result.get("not_indexed").is_none(), "{result}");
    assert_stale(&result, "src/orphan.rs");
}

#[test]
fn absent_sources_are_distinguished_from_ignored_and_non_source_paths() {
    let mut repo = Repo::new();
    std::fs::write(repo.dir.join(".gitignore"), "ignored/\n").unwrap();
    repo.project.put(".gitignore", "ignored/\n");
    for (file, not_indexed) in [
        ("src/never.rs", false),
        ("pkg/never.py", false),
        ("notes.txt", true),
        ("ignored/never.rs", true),
        ("ignored/never.py", true),
    ] {
        let args = json!({"file":file});
        let result = json_answer(answer_imports(&repo.project, args.as_object().unwrap(), None));
        assert_missing(&result, file, false);
        let reason = not_indexed.then_some(tool_support_xiu::NOT_INDEXED);
        assert_eq!(result.get("not_indexed").and_then(Value::as_str), reason, "{result}");
    }
}

#[test]
fn zit_xiu_imports_never_existing_unsupported() {
    let repo = Repo::new();
    let args = json!({"file":"src/never.js"});
    let result = json_answer(answer_imports(&repo.project, args.as_object().unwrap(), None));
    assert_unsupported(&result);
}

#[test]
fn zit_xiu_imports_outside_root() {
    let repo = Repo::new();
    let args = json!({"file":"../outside.rs"});
    let result = json_answer(answer_imports(&repo.project, args.as_object().unwrap(), None));
    assert!(result["not_found"].as_str().is_some_and(|s| !s.is_empty()), "{result}");
    assert_eq!(result["imports"], json!([]));
    assert!(result.get("hash").is_none(), "{result}");
    assert!(result.get("files").is_none(), "{result}");
}
