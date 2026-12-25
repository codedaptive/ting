// codechi:test rit
//! Registered tools honor a CLI-chosen index rather than selecting another root. The worktree notice is skipped on it,
//! but `status` still prints its own worktree warning.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use ::cli::registry::tool_registry;
use ::index::{index_repo, IndexOptions};
use ::search::search::corpus::SearchWriter;
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::{OpenProjects, ProjectOpener};
use ::server_core::protocol::{SessionCall, ToolCall};
use ::shared::test_support::TempDir;
use ::store::{location::{database_path, search_index_file_path}, Store};
use ::tool_support::project::open_indexed_project;
use serde_json::{json, Value};

fn git(dir: &Path, args: &[&str]) {
    assert!(Command::new("git")
        .args(args)
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .status()
        .unwrap()
        .success());
}

fn index(dir: &Path) {
    let db = database_path(dir);
    let store = Store::open_writer(&db).unwrap();
    let mut sidecar = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    assert!(
        index_repo(
            dir,
            &store,
            &IndexOptions {
                threads: 1,
                ..IndexOptions::default()
            },
            &mut sidecar,
            &mut |_| {},
            None,
        )
        .unwrap()
        .success
    );
    store.close().unwrap();
}

#[derive(Clone, Copy, Debug)]
enum Form {
    Bare,
    Session,
    CliRoot,
}

fn answer(
    tool: &str,
    form: Form,
    path: &Path,
    anchor: &Path,
    cli_root: &Path,
    args: Value,
) -> String {
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let call = ToolCall {
        project_path: path.to_path_buf(),
        focus: vec![],
        args: args.as_object().unwrap().clone(),
        anchor: RepoAnchor {
            launch_dir: anchor.to_path_buf(),
            root: anchor.to_path_buf(),
            common_dir: None,
        },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    let registry = tool_registry();
    let tool = registry.get(tool).unwrap();
    let slot = Mutex::new(None);
    let allowlist = ToolAllowlist::default();
    let session = SessionCall::new(&slot, false, &allowlist);
    let result = match form {
        Form::Bare => tool.call(&call),
        Form::Session => tool.call_in_session(&call, &session),
        Form::CliRoot => tool.call_in_session(&call, &session.with_cli_index_root(cli_root)),
    }
    .unwrap();
    assert!(!result.is_error, "{form:?}: {}", result.content[0].text);
    result.content[0].text.clone()
}

fn linked_worktree(main: &Path) -> PathBuf {
    fs::create_dir_all(main).unwrap();
    git(main, &["init", "-q"]);
    fs::write(main.join("main.ts"), "export const main = 1;\n").unwrap();
    git(main, &["add", "main.ts"]);
    git(
        main,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "fixture",
        ],
    );
    index(main);
    let linked = main.join("linked");
    git(
        main,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "linked",
            linked.to_str().unwrap(),
        ],
    );
    linked
}

#[test]
fn zit_answer_call_answers_from_the_cli_root_with_no_worktree_notice() {
    let tmp = TempDir::new("cli-root-worktree");
    let main = tmp.join("main");
    let linked = linked_worktree(&main);
    let cli_root = linked.join("sub");
    fs::create_dir_all(&cli_root).unwrap();
    fs::write(cli_root.join("cli.ts"), "export const cli = 1;\n").unwrap();
    index(&cli_root);

    let notice = "results below come from a different git worktree";
    let mut previous = None;
    for (form, present, absent, has_notice) in [
        (Form::Bare, "main.ts", "cli.ts", true),
        (Form::Session, "main.ts", "cli.ts", true),
        (Form::CliRoot, "cli.ts", "main.ts", false),
    ] {
        let text = answer(
            "files",
            form,
            &linked,
            &main,
            &cli_root,
            json!({}),
        );
        assert!(
            text.contains(present) && !text.contains(absent),
            "{form:?}: {text}"
        );
        assert_eq!(text.contains(notice), has_notice, "{form:?}: {text}");
        if matches!(form, Form::Session) {
            assert_eq!(previous.as_ref(), Some(&text));
        }
        previous = Some(text);
    }
}

#[test]
fn zit_status_keeps_its_worktree_warning_on_a_cli_root() {
    let tmp = TempDir::new("cli-root-status");
    let main = tmp.join("main");
    let linked = linked_worktree(&main);
    let ordinary = answer(
        "status",
        Form::Session,
        &linked,
        &main,
        &main,
        json!({}),
    );
    let cli = answer(
        "status",
        Form::CliRoot,
        &linked,
        &main,
        &main,
        json!({}),
    );
    let warning = "different git working tree";
    assert!(
        cli.lines()
            .any(|line| line.starts_with("> ⚠ ") && line.contains(warning)),
        "{cli}"
    );
    assert!(
        ordinary
            .lines()
            .any(|line| line.starts_with("> ⚠ ") && line.contains(warning)),
        "{ordinary}"
    );
}

#[test]
fn zit_grep_answers_from_the_cli_root() {
    let tmp = TempDir::new("cli-root-grep");
    let root = tmp.join("repo");
    fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q"]);
    fs::write(
        root.join("root.ts"),
        "export const root = 'sharedneedle';\n",
    )
    .unwrap();
    index(&root);
    let sub = root.join("sub");
    fs::create_dir_all(&sub).unwrap();
    fs::write(
        sub.join("inner.ts"),
        "export const inner = 'sharedneedle';\n",
    )
    .unwrap();
    index(&sub);

    for (form, present, absent) in [
        (Form::Bare, "inner.ts", "root.ts"),
        (Form::Session, "inner.ts", "root.ts"),
        (Form::CliRoot, "root.ts", "inner.ts"),
    ] {
        let text = answer(
            "grep",
            form,
            &root.join("sub/deep/missing"),
            &root,
            &root,
            json!({"pattern": "sharedneedle"}),
        );
        assert!(
            text.contains(present) && !text.contains(absent),
            "{form:?}: {text}"
        );
    }
}
