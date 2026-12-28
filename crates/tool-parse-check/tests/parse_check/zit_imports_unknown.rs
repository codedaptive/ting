// codechi:test zit
use ::repo_state::Vcs;
use ::shared::Language;
use ::tool_parse_check::handlers::xiu_imports::answer_imports;
use ::tool_support::project::test_project::{file_record, TestProject};
use serde_json::{json, Value};

use crate::xiu_c_fixture::{json_answer, RecordingFreshSync};

#[test]
fn answer_imports_does_not_read_a_recorded_unknown_path() {
    let mut record = file_record("a.rs", Language::Rust, 1);
    record.content_hash = ::source_files::hash_content("use old::item;\n");
    let fixture = TestProject::with_rows("imports-unknown", &[], &[], &[record], false);
    fixture.git(&["init", "-q"]);
    std::fs::write(fixture.root().join("a.rs"), "use changed::item;\n").unwrap();
    let project = fixture.open();
    std::fs::write(fixture.root().join(".git/config"), "[broken\n").unwrap();
    let result = ::shared::git::default_vcs().working_copy_root(fixture.root());
    assert!(matches!(result, Err(::repo_state::VcsError::Failed(_)) | Err(::repo_state::VcsError::Unavailable)), "{result:?}");
    let sync = RecordingFreshSync::default();
    let args = json!({"file": "a.rs"});
    let answer = json_answer(answer_imports(&project, args.as_object().unwrap(), Some(&sync)));
    assert_eq!(answer.get("hash"), Some(&Value::Null), "{answer}");
    assert_eq!(answer["not_indexed"], "not read: version control did not answer whether the sparse folder holds this path", "{answer}");
    assert_eq!(answer["imports"], json!([]), "{answer}");
    assert!(sync.0.lock().unwrap().is_empty());
}
