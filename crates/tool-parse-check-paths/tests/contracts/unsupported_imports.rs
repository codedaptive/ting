use crate::xiu_c_fixture::{json_answer, RecordingFreshSync, Repo};
use serde_json::{json, Value};
use tool_parse_check_paths::xiu_imports::answer_imports;

fn assert_unsupported(result: &Value) {
    assert_eq!(result["unsupported"], "not supported for javascript yet", "{result}");
    assert!(result["indexState"].is_array(), "{result}");
    assert_eq!(result.as_object().unwrap().len(), 2, "{result}");
}

#[test]
fn zit_xiu_imports_unsupported() {
    let repo = Repo::new();
    let args = json!({"file":"other.js"});
    let result = json_answer(answer_imports(&repo.project, args.as_object().unwrap(), None));
    assert_unsupported(&result);
}

#[test]
fn zit_xiu_imports_unsupported_stale_skips_sync() {
    let mut repo = Repo::new();
    std::fs::write(repo.dir.join("other.js"), "export function changed() {}\n").unwrap();
    repo.project.put("other.js", "export function changed() {}\n");
    let sync = RecordingFreshSync::default();
    let args = json!({"file":"other.js"});
    let result = json_answer(answer_imports(&repo.project, args.as_object().unwrap(), Some(&sync)));
    assert!(sync.0.lock().unwrap().is_empty());
    assert_unsupported(&result);
}
