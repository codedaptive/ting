// codechi:test rit
use std::sync::Mutex;

use server_core::allowlist::ToolAllowlist;
use server_core::anchor::RepoAnchor;
use server_core::protocol::{SessionCall, ToolCall};

use super::tokens_saved_session::{args, repo, TestSavings};

fn registry_case(name: &str) {
    let repo = repo();
    let call = ToolCall {
        project_path: repo.root().to_path_buf(),
        focus: Vec::new(),
        args: args(name).as_object().unwrap().clone(),
        anchor: RepoAnchor {
            launch_dir: repo.root().to_path_buf(),
            root: repo.root().to_path_buf(),
            common_dir: None,
        },
        projects: repo.projects.clone(),
    };
    let slot = Mutex::new(None);
    let allowlist = ToolAllowlist::default();
    let savings = TestSavings::new(true);
    let session = SessionCall::new(&slot, true, &allowlist).with_savings(&savings);
    let result = ::cli::registry::tool_registry()
        .get(name)
        .unwrap()
        .call_in_session(&call, &session)
        .unwrap();
    assert!(!result.is_error, "{name}: {:?}", result.content);
    let credits = savings.credits.lock().unwrap();
    assert_eq!(credits.len(), 1, "{name}");
    assert!(!credits[0].is_empty(), "{name}");
    let records = savings.records.lock().unwrap();
    assert_eq!(records.len(), 1, "{name}");
    assert_eq!(records[0].0, repo.root());
    assert_eq!(records[0].1, name);
}

macro_rules! cases {
    ($($name:ident),+ $(,)?) => { $(
        #[test]
        #[ignore = "waits for server tokens-saved-host-b (nxlmvxwv#9)"]
        fn $name() { registry_case(stringify!($name)); }
    )+ };
}
cases!(search, callers);
