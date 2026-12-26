// codechi:test rit
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::OpenProjects;
use ::server_core::projects::ProjectOpener;
use ::server_core::projects::ProjectOpenerIn;
use ::server_core::protocol::SessionCall;
use ::server_core::protocol::Tool;
use ::server_core::protocol::ToolCall;
use ::shared::test_repo::init_repo;
use ::shared::test_support::TempDir;
use ::store::location::database_path_in;
use ::store::Store;
use ::tool_grep::handlers::grep::{grep_definition, handle_grep, GrepTool};
use ::tool_support::project::open_indexed_project;
use ::tool_support::project::open_indexed_project_in;
use ::tool_support::registry::ProjectTool;
use serde_json::json;
use std::path::Path;
use std::sync::{Arc, Mutex};

#[test]
fn rit_grep_answers_from_the_admitted_root_and_opens_nothing_else() {
    assert!(
        std::env::var_os("CCTING_DIR").is_none(),
        "run with CCTING_DIR unset: the server's own data folder is read from it"
    );
    let tmp = TempDir::new("grep-call-folder");
    let outer = init_repo(&tmp.join("outer"));
    let nested = outer.join("nested");
    std::fs::create_dir(&nested).unwrap();
    for db in [
        database_path_in(&outer, None),
        database_path_in(&nested, None),
        database_path_in(&nested, Some("cli-data")),
    ] {
        Store::open_writer(&db).unwrap().close().unwrap();
    }
    let tool = GrepTool {
        project: ProjectTool {
            name: "grep",
            definition: grep_definition,
            answer: handle_grep,
            worktree_notice: true,
        },
    };
    let rows: [(&str, bool, Option<&Path>, Option<&str>, &str); 3] = [
        ("bare call", false, None, None, "default outer"),
        ("session, folder without a cli root", true, None, Some("cli-data"), "default outer"),
        ("cli root with a named folder", true, Some(&nested), Some("cli-data"), "in outer/nested cli-data"),
    ];
    let mut failures = Vec::new();
    for (row, in_session, cli_root, cli_folder, expected) in rows {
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
        let slot = Mutex::new(None);
        let allowlist = ToolAllowlist::default();
        let mut session = SessionCall::new(&slot, false, &allowlist).with_cli_folder(cli_folder);
        if let Some(root) = cli_root {
            session = session.with_cli_index_root(root);
        }
        let answered = if in_session { tool.call_in_session(&call, &session) } else { tool.call(&call) };
        let recorded = opens.lock().unwrap().clone();
        match answered {
            Ok(result) if !result.is_error && recorded == [expected] => {}
            other => failures.push(format!("{row}: expected opens [{expected:?}], got {recorded:?} answering {other:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
