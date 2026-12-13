use tool_grep_query::answer_from_nearest;
use server_core_projects::projects::{OpenProjects, ProjectOpener, ProjectOpenerIn};
use tool_protocol::{RepoAnchor, ToolCall};
use shared::test_support::TempDir;
use store::{location::{database_path, database_path_in}, Store};
use tool_support::project::{open_indexed_project, open_indexed_project_in};
use serde_json::json;
use std::path::Path;
use std::sync::{Arc, Mutex};

#[test]
fn rit_nearest_sensitive_root_returns_unprefixed_error() {
    let tmp = TempDir::new("grep-sensitive-nearest");
    let outer = tmp.join("outer");
    let nearest = outer.join("nested");
    std::fs::create_dir_all(&nearest).unwrap();
    for root in [&outer, &nearest] {
        Store::open_writer(&database_path(root))
            .unwrap()
            .close()
            .unwrap();
    }
    let project = ::tool_support::project::IndexedProject::open(&outer).unwrap();
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let call = ToolCall {
        project_path: nearest.join("missing"),
        focus: vec![],
        args: json!({"pattern": "needle"}).as_object().unwrap().clone(),
        anchor: RepoAnchor {
            launch_dir: outer.clone(),
            root: outer,
            common_dir: None,
        },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    let result = answer_from_nearest(&call, &project, &call.args, None, None, None, |path| {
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
    for db in [database_path_in(&outer, None), database_path_in(&passed, None), database_path_in(&nested, Some("cli-data"))] {
        Store::open_writer(&db).unwrap().close().unwrap();
    }
    let project = ::tool_support::project::IndexedProject::open_in(&passed, None).unwrap();
    // (row, cli_index_root, cli_folder, the opens recorded as "opener root[ folder]").
    let rows: [(&str, Option<&Path>, Option<&str>, &[&str]); 2] = [
        ("folder without a cli root", None, Some("cli-data"), &["default outer"]),
        ("cli root with a named folder", Some(&nested), Some("cli-data"), &["in outer/nested cli-data"]),
    ];
    let mut failures = Vec::new();
    for (row, cli_root, cli_folder, expected) in rows {
        let opens = Arc::new(Mutex::new(Vec::<String>::new()));
        let (log, log_in, base, base_in) = (opens.clone(), opens.clone(), tmp.path.clone(), tmp.path.clone());
        let opener: ProjectOpener = Arc::new(move |root| {
            log.lock().unwrap().push(format!("default {}", root.strip_prefix(&base).unwrap().display()));
            open_indexed_project(root)
        });
        let opener_in: ProjectOpenerIn = Arc::new(move |root, name| {
            log_in.lock().unwrap().push(format!("in {} {name}", root.strip_prefix(&base_in).unwrap().display()));
            open_indexed_project_in(root, Some(name))
        });
        let call = ToolCall {
            project_path: nested.join("missing"),
            focus: vec![],
            args: json!({"pattern": "needle"}).as_object().unwrap().clone(),
            anchor: RepoAnchor { launch_dir: outer.clone(), root: outer.clone(), common_dir: None },
            projects: Arc::new(OpenProjects::new(opener, None).with_opener_in(opener_in)),
        };
        let result = answer_from_nearest(&call, &project, &call.args, None, cli_root, cli_folder, |_| None);
        let recorded = opens.lock().unwrap().clone();
        if result.is_error || recorded != expected {
            failures.push(format!("{row}: expected opens {expected:?}, got {recorded:?} answering {:?}", result.content[0].text));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
