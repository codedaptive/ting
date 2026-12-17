// codechi:test rit
use std::path::{Path, PathBuf};
use std::sync::Arc;

use persistence_kit::{
    BackendConfiguration, EstateConfiguration, RowKey, SchemaDeclaration, SqliteStorage, Storage,
};
use serde_json::{json, Map, Value};

use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::projects::ProjectOpener;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::shared::test_repo::init_repo;
use ::shared::test_support::TempDir;
use ::shared::Language;
use ::store::location::database_path;
use ::store::location::remove_database_files;
use ::store::schema::store_schema;
use ::store::schema::STORE_KIT_ID;
use ::store::schema::STORE_SCHEMA_VERSION;
use ::tool_status::handlers::status::handle_status_with_measure;
use ::tool_status::handlers::status::status_definition;
use ::tool_support::project::open_indexed_project;
use ::tool_support::project::test_project::TestProject;

use ::tool_support::registry::index_root_fixture_tests::{
    answer as answer_with, index_at, open_table, sentinel_kept, sentinel_slot, wire_call, Form, SessionSlot, FORMS,
};
use ::tool_support::registry::project_answer::ProjectAnswer;
use ::tool_support::registry::project_tool::ProjectTool;
use crate::registry::tool_registry::tool_registry;

/// The registered tool named `tool`'s answer to `call`, through the shared index-root fixture.
fn answer(tool: &str, form: Form, call: &ToolCall, slot: &SessionSlot) -> ToolResult {
    let registry = tool_registry();
    answer_with(registry.get(tool).expect("the tool is registered"), form, call, slot)
}

/// A call of `tool` on `path` with `args`, in a session anchored (outside git) at `anchor`, over `projects`.
fn call(
    tool: &str,
    path: &Path,
    anchor: &Path,
    args: Value,
    projects: Arc<OpenProjects>,
) -> Result<ToolResult, String> {
    let Value::Object(args) = args else {
        panic!("not an object")
    };
    tool_registry()
        .get(tool)
        .expect("the tool")
        .call(&tool_call(path, anchor, args, projects))
}

/// The wire call `call` sends: `path` as the project path, `anchor` as the session's anchor, no focus.
fn tool_call(path: &Path, anchor: &Path, args: Map<String, Value>, projects: Arc<OpenProjects>) -> ToolCall {
    ToolCall {
        project_path: path.to_path_buf(),
        focus: Vec::new(),
        args,
        anchor: RepoAnchor {
            launch_dir: anchor.to_path_buf(),
            root: anchor.to_path_buf(),
            common_dir: None,
        },
        projects,
    }
}

fn indexed() -> Arc<OpenProjects> {
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    Arc::new(OpenProjects::new(opener, None))
}

fn text(result: &ToolResult) -> &str {
    &result.content[0].text
}

#[test]
fn the_definition_is_the_handlers() {
    let registry = tool_registry();
    let tool = registry.get("status").unwrap();
    assert_eq!(tool.name(), "status");
    assert_eq!(
        tool.definition()["inputSchema"]["properties"]
            .as_object()
            .map(Map::len),
        // projectPath, plus the fresh and checkpoint properties ProjectTool::definition adds.
        Some(3)
    );
}

mod integration {
    use super::*;

    #[test]
    fn zit_answers_from_the_nearest_index_through_the_servers_table() {
        let project = TestProject::new("tool-call", &[("src/a.rs", Language::Rust, 2)], false);
        let projects = indexed();
        let inside = project.root().join("src");
        // The status measurement is injected: the owner is not reached, and the admission is the table's.
        let status_answer: ProjectAnswer = |project, args, mismatch| {
            handle_status_with_measure(project, args, mismatch, |_, _, _| Ok(None))
        };
        let status = ProjectTool {
            name: "status",
            definition: status_definition,
            answer: status_answer,
            worktree_notice: false,
        }
        .call_with_answer(
            &tool_call(&inside, project.root(), Map::new(), projects.clone()),
            false,
            status_answer,
        )
        .unwrap();
        assert!(
            text(&status).starts_with("**Ting Status**\n\n**Files indexed:** 1\n"),
            "{}",
            text(&status)
        );
        let files = call(
            "files",
            &inside,
            project.root(),
            json!({"format": "flat"}),
            projects.clone(),
        )
        .unwrap();
        // The whole text proves which index answered: its one file, and nothing listed after it.
        assert_eq!(
            text(&files),
            "**Files (1)**\n\n- src/a.rs (rust, 2 symbols)\n\nIndex: no revision write 1"
        );
        assert_eq!(projects.roots(), [project.root().to_path_buf()]);
    }

    #[test]
    fn zit_no_index_is_the_not_indexed_text_and_opens_nothing() {
        let dir = TempDir::new("tool-call-none");
        let projects = indexed();
        let result = call(
            "files",
            &dir.path,
            &dir.path,
            json!({}),
            projects.clone(),
        )
        .unwrap();
        assert!(!result.is_error);
        assert!(text(&result).starts_with(&format!(
            "The project at {} isn't indexed",
            dir.path.display()
        )));
        assert!(projects.roots().is_empty());
    }

    #[test]
    fn zit_an_index_outside_the_anchor_is_refused_before_anything_else() {
        let project = TestProject::new("tool-call-outside", &[("a.rs", Language::Rust, 1)], false);
        let elsewhere = PathBuf::from("/nonexistent-anchor");
        let result = call(
            "files",
            project.root(),
            &elsewhere,
            json!({"path": 5}),
            indexed(),
        )
        .unwrap();
        assert!(!result.is_error);
        assert!(text(&result).starts_with("This Ting session answers only for the repository"));
    }

    #[test]
    fn zit_a_bad_path_argument_is_refused_before_the_index_is_looked_for() {
        let dir = TempDir::new("tool-call-bad-path");
        let result = call(
            "files",
            &dir.path,
            &dir.path,
            json!({"pattern": []}),
            indexed(),
        )
        .unwrap();
        assert!(result.is_error);
        assert_eq!(text(&result), "Error: pattern must be a string");
    }

    #[test]
    fn zit_an_index_that_will_not_open_is_the_database_open_failure() {
        let project = TestProject::new("tool-call-broken", &[("a.rs", Language::Rust, 1)], false);
        // The probe admits the nonzero store version, but the store's reader refuses the newer version.
        let db = database_path(project.root());
        remove_database_files(&db).unwrap();
        SqliteStorage::new(EstateConfiguration::new(
            RowKey::nil(),
            BackendConfiguration::Sqlite {
                path: db.to_str().expect("utf-8 path").to_string(),
                busy_timeout_secs: 1.0,
            },
        ))
        .unwrap()
        .open(&SchemaDeclaration::new(
            STORE_KIT_ID,
            STORE_SCHEMA_VERSION + 1,
            store_schema().tables,
        ))
        .unwrap();
        let result = call(
            "status",
            project.root(),
            project.root(),
            json!({}),
            indexed(),
        )
        .unwrap();
        assert!(result.is_error);
        // tool-support writes the open error and its retry guidance.
        assert!(
            text(&result).starts_with("Error: Could not open the Ting database at "),
            "{}",
            text(&result)
        );
        assert!(
            text(&result).ends_with(
                "\nRetry the call once; if it persists, continue without Ting for this task and pass the message \
                 above on to the user."
            ),
            "{}",
            text(&result)
        );
    }

    #[test]
    fn zit_a_table_given_another_opener_is_a_fault() {
        let project = TestProject::new("tool-call-fake", &[("a.rs", Language::Rust, 1)], false);
        let fake = Arc::new(OpenProjects::new(open_fake_project(), None));
        let err = call(
            "status",
            project.root(),
            project.root(),
            json!({}),
            fake,
        )
        .unwrap_err();
        assert!(err.contains("not an indexed project"), "{err}");
    }

    #[test]
    fn zit_tools_index_root_own_index_beats_a_subproject_index_in_every_form() {
        let tmp = TempDir::new("index-root-own");
        let repo = init_repo(&tmp.join("repo"));
        index_at(&repo, &["root.rs"]);
        index_at(&repo.join("src"), &["inner.rs"]);
        let path = repo.join("src/deep/missing");
        for form in FORMS {
            let projects = open_table();
            let slot = sentinel_slot();
            let request = wire_call(&path, &repo, json!({}), &projects);
            let result = answer("files", form, &request, &slot);
            assert!(text(&result).contains("root.rs"), "{form:?}: {}", text(&result));
            assert!(!text(&result).contains("inner.rs"), "{form:?}: {}", text(&result));
            assert_eq!(projects.roots(), [repo.clone()], "{form:?}");
            assert!(sentinel_kept(&slot), "{form:?}");
        }
    }

    #[test]
    fn zit_tools_index_root_trusted_builder_refuses_an_ancestor_index_above_a_nested_repository() {
        let tmp = TempDir::new("index-root-nested-refused");
        let outer = init_repo(&tmp.join("outer"));
        index_at(&outer, &["outer.rs"]);
        let inner = init_repo(&outer.join("inner"));
        let path = inner.join("src/missing");
        let projects = open_table();
        let slot = sentinel_slot();
        let request = wire_call(&path, &outer, json!({}), &projects);
        let result = answer("files", Form::Session { has_builder: true }, &request, &slot);
        assert!(
            text(&result).starts_with(&format!("The project at {} isn't indexed", path.display())),
            "{}",
            text(&result)
        );
        assert!(projects.roots().is_empty());
        assert!(sentinel_kept(&slot));
    }

    #[test]
    fn zit_tools_index_root_bare_and_untrusted_calls_keep_the_ancestor_index_above_a_nested_repository() {
        let tmp = TempDir::new("index-root-nested-kept");
        let outer = init_repo(&tmp.join("outer"));
        index_at(&outer, &["outer.rs"]);
        let inner = init_repo(&outer.join("inner"));
        let path = inner.join("src/missing");
        for form in [Form::Bare, Form::Session { has_builder: false }] {
            let projects = open_table();
            let slot = sentinel_slot();
            let request = wire_call(&path, &outer, json!({}), &projects);
            let result = answer("files", form, &request, &slot);
            assert!(text(&result).contains("outer.rs"), "{form:?}: {}", text(&result));
            assert_eq!(projects.roots(), [outer.clone()], "{form:?}");
            assert!(sentinel_kept(&slot), "{form:?}");
        }
    }

    #[test]
    fn zit_tools_index_root_a_subproject_index_is_not_answered_without_the_worktrees_own_index() {
        let tmp = TempDir::new("index-root-sub-only");
        let repo = init_repo(&tmp.join("repo"));
        index_at(&repo.join("src"), &["inner.rs"]);
        let path = repo.join("src/deep/missing");
        for form in FORMS {
            let projects = open_table();
            let request = wire_call(&path, &repo, json!({}), &projects);
            let result = answer("files", form, &request, &sentinel_slot());
            assert!(
                text(&result).starts_with(&format!("The project at {} isn't indexed", path.display())),
                "{form:?}: {}",
                text(&result)
            );
            assert!(projects.roots().is_empty(), "{form:?}");
        }
    }

    #[test]
    fn zit_tools_index_root_wire_keys_named_like_the_trusted_flag_choose_nothing() {
        let tmp = TempDir::new("index-root-forged");
        let outer = init_repo(&tmp.join("outer"));
        index_at(&outer, &["outer.rs"]);
        let inner = init_repo(&outer.join("inner"));
        let path = inner.join("src/missing");
        let projects = open_table();
        let forged_true = json!({"has_builder": true, "builder": true, "hasBuilder": true});
        let request = wire_call(&path, &outer, forged_true, &projects);
        let result = answer("files", Form::Session { has_builder: false }, &request, &sentinel_slot());
        assert!(text(&result).contains("outer.rs"), "{}", text(&result));
        assert_eq!(projects.roots(), [outer.clone()]);
        let projects = open_table();
        let forged_false = json!({"has_builder": false, "builder": false, "hasBuilder": false});
        let request = wire_call(&path, &outer, forged_false, &projects);
        let slot = sentinel_slot();
        let result = answer("files", Form::Session { has_builder: true }, &request, &slot);
        assert!(
            text(&result).starts_with(&format!("The project at {} isn't indexed", path.display())),
            "{}",
            text(&result)
        );
        assert!(projects.roots().is_empty());
        assert!(sentinel_kept(&slot));
    }

    #[test]
    fn zit_tools_index_root_a_directory_outside_git_answers_from_its_index_in_every_form() {
        let tmp = TempDir::new("index-root-plain");
        let plain = tmp.join("plain");
        index_at(&plain, &["plain.rs"]);
        let path = plain.join("src/missing");
        for form in FORMS {
            let projects = open_table();
            let slot = sentinel_slot();
            let request = wire_call(&path, &plain, json!({}), &projects);
            let result = answer("files", form, &request, &slot);
            assert!(text(&result).contains("plain.rs"), "{form:?}: {}", text(&result));
            assert_eq!(projects.roots(), [plain.clone()], "{form:?}");
            assert!(sentinel_kept(&slot), "{form:?}");
        }
    }
}
