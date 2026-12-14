use tool_grep_query::answer_from_nearest;
use root_api::RepoAnchor;
use tool_protocol::ToolCall;
use shared::test_support::TempDir;
use serde_json::json;
use std::path::Path;
use std::sync::Arc;
use project_fake::FakeProject;
use project_fake::Table;

#[test]
fn rit_nearest_sensitive_root_returns_unprefixed_error() {
    let tmp = TempDir::new("grep-sensitive-nearest");
    let outer = tmp.join("outer");
    let nearest = outer.join("nested");
    std::fs::create_dir_all(&nearest).unwrap();
    let project = FakeProject::new(&outer);
    let call = ToolCall {
        project_path: nearest.join("missing"),
        focus: vec![],
        args: json!({"pattern": "needle"}).as_object().unwrap().clone(),
        anchor: RepoAnchor {
            launch_dir: outer.clone(),
            root: outer,
            common_dir: None,
        },
        projects: Arc::new(Table::at(&nearest)),
    };
    let result = answer_from_nearest(&call, &project, &call.args, None, None, None,
        |path| {
        (path == nearest).then(|| "chosen nearest root is sensitive".to_string())
    });
    assert!(result.is_error, "{}", result.content[0].text);
    assert_eq!(result.content[0].text, "chosen nearest root is sensitive");
}

#[test]
fn answer_from_nearest_picks_and_opens_in_the_calls_data_folder() {
    assert!(
        std::env::var_os("CCTING_DIR").is_none(),
        "run with CCTING_DIR unset: the server's own data folder is read from it"
    );
    let tmp = TempDir::new("grep-call-folder");
    // `outer` holds an index in the default folder, `outer/nested` one only in the folder named `cli-data`, and
    // the passed project is a third root, so each row's open of the nearest root is recorded.
    let outer = tmp.join("outer");
    let nested = outer.join("nested");
    let passed = tmp.join("passed");
    for dir in [&nested, &passed] {
        std::fs::create_dir_all(dir).unwrap();
    }
    let project = FakeProject::new(&passed);
    for (cli_root, selected, folder) in [(None, &outer, None), (Some(nested.as_path()), &nested, Some("cli-data"))] {
        let mut projects = Table::default();
        projects.register(None, Arc::new(FakeProject::new(&outer)));
        projects.register(Some("cli-data"), Arc::new(FakeProject::new(&nested)));
        let projects = Arc::new(projects);
        let call = ToolCall {
            project_path: nested.join("missing"),
            focus: vec![],
            args: json!({"pattern":"needle"}).as_object().unwrap().clone(),
            anchor: RepoAnchor { launch_dir: outer.clone(), root: outer.clone(), common_dir: None },
            projects: projects.clone(),
        };
        let result = answer_from_nearest(&call, &project, &call.args, None, cli_root, Some("cli-data"),
            |_| None);
        assert!(!result.is_error, "{result:?}");
        assert_eq!(*projects.opens.lock().unwrap(), [(selected.clone(), folder.map(str::to_owned))]);
    }
}

#[test]
fn selected_root_routes_without_extra_opens() {
    let root = Path::new("/project");
    let project = FakeProject::new(root);
    let log = Arc::new(Table::default());
    let call = ToolCall {
        project_path: root.into(),
        focus: vec![],
        args: Default::default(),
        anchor: RepoAnchor { launch_dir: root.into(), root: root.into(), common_dir: None },
        projects: log.clone(),
    };
    let query = |selected: Option<&Path>| answer_from_nearest(
        &call, &project, &call.args, None, selected, None, |_| None,
    );
    for selection in [None, Some(root)] {
        let reply = query(selection);
        assert!(!reply.is_error);
        assert_eq!(reply.content[0].text, "grep needs a `pattern` string (a regex, or a literal with fixed: true).");
    }
    let refusal = query(Some(Path::new("/outside")));
    assert!(!refusal.is_error);
    assert!(refusal.content[0].text.contains("at /outside, outside that repository"));
    assert!(log.opens.lock().unwrap().is_empty());
    let missing = root.join("missing");
    let failed = query(Some(&missing));
    assert!(failed.is_error);
    assert_eq!(failed.content[0].text, format!(
        "Error: unregistered project {}{}", missing.display(), tool_support_arguments::OPEN_FAILURE_GUIDANCE
    ));
    assert_eq!(log.opens.lock().unwrap()[0].0, missing);
}
