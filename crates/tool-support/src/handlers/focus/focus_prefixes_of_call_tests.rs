// codechi:test zit
use super::focus_prefixes_of_call;
use crate::project::test_project::TestProject;
use serde_json::json;

#[test]
fn only_finding_tools_allow_repo_override_and_focus_stays_call_local() {
    let project = TestProject::with_rows("focus-of-call", &[], &[], &[], false);
    let opened = project.open();
    let args = json!({"__cgSessionFocus":["src"], "scope":"repo"});
    assert_eq!(
        focus_prefixes_of_call(&opened, args.as_object().unwrap(), true),
        None
    );
    assert_eq!(
        focus_prefixes_of_call(&opened, args.as_object().unwrap(), false),
        Some(vec!["src".into()])
    );
    let args = json!({"__cgSessionFocus":["lib"], "scope":"focus"});
    assert_eq!(
        focus_prefixes_of_call(&opened, args.as_object().unwrap(), true),
        Some(vec!["lib".into()])
    );
    let args = json!({});
    assert_eq!(
        focus_prefixes_of_call(&opened, args.as_object().unwrap(), true),
        None
    );
}
