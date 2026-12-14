use crate::xiu_c_fixture::{assert_hash, json_answer, RecordingFreshSync, Repo, SyncingFreshSync};
use crate::xiu_module_path::{assert_fresh, assert_stale};
use serde_json::{json, Value};
use tool_parse_check_paths::xiu_module_path::answer_module_path;

#[test]
fn zit_xiu_module_path_stale() {
    let mut repo = Repo::new();
    std::fs::write(repo.dir.join("src/a/b.rs"), "pub fn changed() {}\n").unwrap();
    repo.project.put("src/a/b.rs", "pub fn changed() {}\n");
    let args = json!({"file":"src/a/b.rs", "language":"rust"});
    let result = json_answer(answer_module_path(&repo.project, args.as_object().unwrap(), None));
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

fn after_sync(stale: bool) {
    let mut repo = Repo::new();
    std::fs::write(repo.dir.join("src/a/b.rs"), "pub fn changed() {}\n").unwrap();
    repo.project.put("src/a/b.rs", "pub fn changed() {}\n");
    let write = SyncingFreshSync(Default::default(), &repo.project);
    let missed = RecordingFreshSync::default();
    let sync: &dyn tool_protocol::FreshSync = if stale { &missed } else { &write };
    let args = json!({"file":"src/a/b.rs", "language":"rust"});
    let result = json_answer(answer_module_path(&repo.project, args.as_object().unwrap(), Some(sync)));
    let calls = if stale { &missed.0 } else { &write.0 };
    assert_eq!(*calls.lock().unwrap(), vec![repo.dir.path.clone()]);
    assert_eq!(result["hash"], "51cb778f1212bb990b9f934d0d7c1195703f226d0353e8a42e9b750887588368");
    assert_eq!(result["files"], json!([{"file":"src/a/b.rs","hash":result["hash"],"stale":stale}]), "{result}");
    if stale { assert_stale(&result, "src/a/b.rs"); } else { assert_fresh(&result); }
}

#[test]
fn zit_xiu_module_path_stale_synced() { after_sync(false); }

#[test]
fn zit_xiu_module_path_stale_sync_incomplete() { after_sync(true); }

#[test]
fn zit_xiu_module_path_deleted_sync_incomplete() {
    let repo = Repo::new();
    std::fs::remove_file(repo.dir.path.join("src/orphan.rs")).unwrap();
    let sync = RecordingFreshSync::default();
    let args = json!({"file":"src/orphan.rs", "language":"rust"});
    let result = json_answer(answer_module_path(
        &repo.project,
        args.as_object().unwrap(),
        Some(&sync),
    ));
    assert_eq!(*sync.0.lock().unwrap(), vec![repo.dir.path.clone()]);
    assert_eq!(result.get("hash"), Some(&Value::Null), "{result}");
    assert_stale(&result, "src/orphan.rs");
}
