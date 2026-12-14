use serde_json::json;
use tool_support_focus::focus_prefixes_of_call;
use project_fake::FakeProject;

#[test]
fn only_finding_tools_allow_repo_override_and_focus_stays_call_local() {
    let opened = FakeProject::new("/fixture");
    let args = json!({"__cgSessionFocus":["src"], "scope":"repo"});
    assert_eq!(focus_prefixes_of_call(&opened, args.as_object().unwrap(), true), None);
    assert_eq!(focus_prefixes_of_call(&opened, args.as_object().unwrap(), false), Some(vec!["src".into()]));
    let args = json!({"__cgSessionFocus":["lib"], "scope":"focus"});
    assert_eq!(focus_prefixes_of_call(&opened, args.as_object().unwrap(), true), Some(vec!["lib".into()]));
    let args = json!({});
    assert_eq!(focus_prefixes_of_call(&opened, args.as_object().unwrap(), true), None);
}
