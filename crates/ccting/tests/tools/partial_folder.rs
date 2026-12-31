// codechi:test rit
use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use ::cli::registry::tool_registry;
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::{OpenProjects, ProjectOpener};
use ::server_core::protocol::{ToolCall, ToolResult};
use ::shared::test_support::TempDir;
use ::shared::{Language, NodeKind};
use ::store::location::database_path;
use ::store::{LayeredStore, Store, StoreBatch};
use ::tool_explore::handlers::explore::handle_explore;
use ::tool_grep::handlers::grep::handle_grep;
use ::tool_nav::handlers::callers::handle_callers::handle_callers;
use ::tool_nav::handlers::files::{files_definition, handle_files};
use ::tool_nav::handlers::impact::handle_impact::handle_impact;
use ::tool_node::handlers::node::handle_file_view;
use ::tool_status::handlers::status::{handle_status, StatusLineage};
use ::tool_support::folder::{
    is_outside_folder, is_partial_folder, is_partial_index, outside_folder_text, sparse_hold_of,
    sparse_top_of, unheld_path_counts, SparseHold, PARTIAL_INDEX_SIGN,
};
use ::tool_support::completeness::{stale_files_with, NotIndexedCounts};
use ::tool_support::handlers::test_graph::symbol;
use ::tool_support::project::{open_indexed_project, open_indexed_project_over, IndexedProject};
use ::tool_support::project::test_project::{file_record, TestProject};
use ::tool_support::registry::project_tool::ProjectTool;
use serde_json::json;

pub(crate) fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .current_dir(root)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

pub(crate) fn init_git(root: &Path) {
    git(root, &["init", "-q"]);
    for (path, content) in [
        ("inside/a.rs", "pub fn alpha() {}\n"),
        ("outside/b.rs", "pub fn beta() {}\n"),
    ] {
        let file = root.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, content).unwrap();
    }
    git(root, &["add", "inside/a.rs", "outside/b.rs"]);
    git(
        root,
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
}

#[test]
fn zit_sparse_hold_keeps_present_skip_worktree_path_held_by_patterns() {
    let repo = TempDir::new("present-skip-worktree");
    init_git(&repo.path);
    git(&repo.path, &["sparse-checkout", "set", "inside", "outside"]);
    git(&repo.path, &["update-index", "--skip-worktree", "outside/b.rs"]);
    assert!(repo.path.join("outside/b.rs").exists());
    let vcs = ::shared::git::default_vcs();
    assert_eq!(
        sparse_hold_of(&vcs, &sparse_top_of(&vcs, &repo.path), "outside/b.rs"),
        SparseHold::Held,
    );
}

fn project(partial: bool) -> TestProject {
    let nodes = [symbol(
        "alpha",
        NodeKind::Function,
        "alpha",
        "inside/a.rs",
        1,
    )];
    let files = [file_record("inside/a.rs", Language::Rust, 1)];
    let project = TestProject::with_rows("partial-folder", &nodes, &[], &files, true);
    init_git(project.root());
    if partial {
        git(project.root(), &["sparse-checkout", "set", "inside"]);
    }
    std::fs::write(project.root().join("inside/notes.md"), "not indexed\n").unwrap();
    project
}

fn layered_sparse() -> (TestProject, TempDir) {
    layered_sparse_over(project(false))
}

pub(crate) fn layered_sparse_over(base: TestProject) -> (TestProject, TempDir) {
    let top = TempDir::new("layered-sparse");
    init_git(&top.path);
    git(&top.path, &["sparse-checkout", "set", "inside"]);
    let layer = LayeredStore::create(
        &database_path(&top.path),
        Box::new(Store::open_reader(&database_path(base.root())).unwrap()),
    ).unwrap();
    drop(layer);
    (base, top)
}

pub(crate) fn head_file_source(root: &Path) -> Arc<dyn ::shared::FileSource> {
    let vcs = Arc::new(::repo_state::GitVcs::default());
    let git = vcs.clone();
    let commit_root = root.to_path_buf();
    let commit = Arc::new(
        move |head: Option<&::repo_state::Revision>, read: &mut dyn FnMut(&dyn ::shared::FileSource)| {
            read(&::shared::RevisionFileSource::new(
                &*git,
                &commit_root,
                head,
                Some(::shared::HeldPaths {
                    source: &::source_files::DiskFileSource,
                    is_held: &|_: &str| false,
                }),
            ));
        },
    );
    Arc::new(::repo_state::OwnedLayerFileSource::new(
        vcs,
        root.to_path_buf(),
        Arc::new(::source_files::DiskFileSource),
        commit,
    ))
}

fn jj_field(field: u8, bytes: &[u8]) -> Vec<u8> {
    let mut result = vec![(field << 3) | 2];
    let mut len = bytes.len();
    while len >= 128 {
        result.push(u8::try_from(len & 127).unwrap() | 128);
        len >>= 7;
    }
    result.push(u8::try_from(len).unwrap());
    result.extend_from_slice(bytes);
    result
}

fn tree_state(root: &Path, bytes: &[u8]) {
    let dir = root.join(".jj/working_copy");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("tree_state"), bytes).unwrap();
}

macro_rules! cases {
    ($runner:ident; $($name:ident: $arg:expr),+ $(,)?) => {
        $(#[test] fn $name() { $runner($arg); })+
    };
}

fn unheld_count((case, expected): (&str, NotIndexedCounts)) {
    let dir = TempDir::new("unheld-paths");
    if case != "none" {
        init_git(&dir.path);
        std::fs::write(dir.path.join("outside/notes.md"), "notes\n").unwrap();
        let extra = if case.ends_with("-shebang") {
            Some(("outside/run", "#!/usr/bin/env python3\nprint('hello')\n"))
        } else if case.ends_with("-plain") {
            Some(("outside/plain", "just text\n"))
        } else {
            None
        };
        if let Some((path, content)) = extra {
            std::fs::write(dir.path.join(path), content).unwrap();
            git(&dir.path, &["add", path]);
        }
        if case.contains("-theme") {
            for (path, content) in [("templates/index.json", "{}\n"), ("layout/theme.liquid", "{{ content_for_layout }}\n")] {
                if case.ends_with("-untracked") && path == "layout/theme.liquid" {
                    continue;
                }
                let file = dir.path.join(path);
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(file, content).unwrap();
                git(&dir.path, &["add", path]);
            }
        }
        git(&dir.path, &["add", "outside/notes.md"]);
        git(&dir.path, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "add notes"]);
        if case.starts_with("jj-sparse-") {
            if let Some((path, _)) = extra {
                std::fs::remove_file(dir.path.join(path)).unwrap();
            }
            if case.contains("-theme") {
                std::fs::remove_file(dir.path.join("templates/index.json")).unwrap();
                if !case.ends_with("-untracked") {
                    std::fs::remove_file(dir.path.join("layout/theme.liquid")).unwrap();
                }
            }
        }
    }
    match case {
        "git-sparse" | "git-sparse-shebang" | "git-sparse-plain" | "git-sparse-theme" | "git-sparse-theme-untracked" => git(&dir.path, &["sparse-checkout", "set", "inside"]),
        "git-sparse-theme-held-deleted" => {
            git(&dir.path, &["sparse-checkout", "set", "inside", "layout"]);
            std::fs::remove_file(dir.path.join("layout/theme.liquid")).unwrap();
        }
        "git-all" => git(&dir.path, &["sparse-checkout", "set", "inside", "outside"]),
        "jj-sparse" | "jj-sparse-shebang" | "jj-sparse-plain" | "jj-sparse-theme" | "jj-sparse-theme-untracked" => tree_state(&dir.path, &jj_field(3, &jj_field(1, b"inside"))),
        "jj-sparse-theme-held-deleted" => tree_state(&dir.path, &jj_field(3, &[jj_field(1, b"inside"), jj_field(1, b"layout")].concat())),
        "jj-all" => tree_state(&dir.path, &jj_field(3, &jj_field(1, b""))),
        _ => {}
    }
    if case.ends_with("-untracked") {
        std::fs::create_dir_all(dir.path.join("layout")).unwrap();
        std::fs::write(dir.path.join("layout/theme.liquid"), "{{ content_for_layout }}\n").unwrap();
    }
    assert_eq!(unheld_path_counts(&dir.path), Some(expected), "{case}");
}
cases!(unheld_count;
    zit_unheld_git_sparse: ("git-sparse", NotIndexedCounts { code: 1, data: 1 }),
    zit_unheld_git_sparse_shebang: ("git-sparse-shebang", NotIndexedCounts { code: 2, data: 1 }),
    zit_unheld_git_sparse_plain: ("git-sparse-plain", NotIndexedCounts { code: 1, data: 1 }),
    zit_unheld_git_sparse_theme: ("git-sparse-theme", NotIndexedCounts { code: 3, data: 1 }),
    zit_unheld_git_sparse_theme_untracked: ("git-sparse-theme-untracked", NotIndexedCounts { code: 1, data: 2 }),
    zit_unheld_git_sparse_theme_held_deleted: ("git-sparse-theme-held-deleted", NotIndexedCounts { code: 1, data: 2 }),
    zit_unheld_git_all: ("git-all", NotIndexedCounts { code: 0, data: 0 }),
    zit_unheld_git_full: ("git-full", NotIndexedCounts { code: 0, data: 0 }),
    zit_unheld_jj_sparse: ("jj-sparse", NotIndexedCounts { code: 1, data: 1 }),
    zit_unheld_jj_sparse_shebang: ("jj-sparse-shebang", NotIndexedCounts { code: 2, data: 1 }),
    zit_unheld_jj_sparse_plain: ("jj-sparse-plain", NotIndexedCounts { code: 1, data: 1 }),
    zit_unheld_jj_sparse_theme: ("jj-sparse-theme", NotIndexedCounts { code: 3, data: 1 }),
    zit_unheld_jj_sparse_theme_untracked: ("jj-sparse-theme-untracked", NotIndexedCounts { code: 1, data: 2 }),
    zit_unheld_jj_sparse_theme_held_deleted: ("jj-sparse-theme-held-deleted", NotIndexedCounts { code: 1, data: 2 }),
    zit_unheld_jj_all: ("jj-all", NotIndexedCounts { code: 0, data: 0 }),
    zit_unheld_no_repo: ("none", NotIndexedCounts { code: 0, data: 0 }),
);

fn zit_flat_sparse_grep_leaves_out_a_left_out_path(present: bool) {
    let nodes = [
        symbol("alpha", NodeKind::Function, "alpha", "inside/a.rs", 1),
        symbol("beta", NodeKind::Function, "beta", "outside/b.rs", 1),
    ];
    let files = [
        file_record("inside/a.rs", Language::Rust, 1),
        file_record("outside/b.rs", Language::Rust, 1),
    ];
    let fixture = TestProject::with_rows("left-out-grep", &nodes, &[], &files, true);
    init_git(fixture.root());
    git(fixture.root(), &["sparse-checkout", "set", "inside"]);
    let outside = fixture.root().join("outside/b.rs");
    assert!(!outside.exists());
    if present {
        std::fs::create_dir_all(outside.parent().unwrap()).unwrap();
        std::fs::write(&outside, "pub fn beta() {}\n").unwrap();
    }
    let project = fixture.open();
    let args = json!({"pattern": "beta"}).as_object().unwrap().clone();
    let result = handle_grep(&project, &args, None);
    let text = &result.content[0].text;
    assert!(!result.is_error, "{text}");
    assert!(!text.contains("outside/b.rs"), "{text}");
    assert!(!text.contains("could not be read"), "{text}");
    let args = json!({"pattern": "alpha"}).as_object().unwrap().clone();
    let text = &handle_grep(&project, &args, None).content[0].text;
    assert!(text.contains("inside/a.rs"), "{text}");
}

cases!(zit_flat_sparse_grep_leaves_out_a_left_out_path;
    zit_flat_sparse_grep_leaves_out_a_left_out_path_absent: false,
    zit_flat_sparse_grep_leaves_out_a_left_out_path_present_on_disk: true,
);

fn zit_flat_grep_sparse_state(case: &str) {
    let nodes = [
        symbol("alpha", NodeKind::Function, "alpha", "inside/a.rs", 1),
        symbol("beta", NodeKind::Function, "beta", "outside/b.rs", 1),
    ];
    let files = [
        file_record("inside/a.rs", Language::Rust, 1),
        file_record("outside/b.rs", Language::Rust, 1),
    ];
    let fixture = TestProject::with_rows("flat-grep-sparse-state", &nodes, &[], &files, true);
    init_git(fixture.root());
    git(fixture.root(), &["sparse-checkout", "set", "inside"]);
    let (pattern, path, listed) = match case {
        "disabled" => {
            git(fixture.root(), &["sparse-checkout", "disable"]);
            ("beta", "outside/b.rs", true)
        }
        "vcs-error" => {
            let patterns = fixture.root().join(".git/info/sparse-checkout");
            std::fs::remove_file(&patterns).unwrap();
            std::fs::create_dir(&patterns).unwrap();
            ("alpha", "inside/a.rs", false)
        }
        _ => unreachable!(),
    };
    let args = json!({"pattern": pattern}).as_object().unwrap().clone();
    let result = handle_grep(&fixture.open(), &args, None);
    let text = &result.content[0].text;
    assert!(!result.is_error, "{case}: {text}");
    assert_eq!(text.contains(path), listed, "{case}: {text}");
}
cases!(zit_flat_grep_sparse_state;
    zit_flat_grep_disabled_sparse_checkout_keeps_the_path_the_patterns_leave_out: "disabled",
    zit_flat_grep_version_control_error_keeps_the_path_out_of_hits: "vcs-error",
);

#[test]
fn zit_flat_grep_nested_in_a_sparse_repository_leaves_out_a_left_out_path() {
    let repo = TempDir::new("nested-sparse-grep");
    for (path, content) in [
        ("sub/inside/a.rs", "pub fn alpha() {}\n"),
        ("sub/outside/b.rs", "pub fn beta() {}\n"),
    ] {
        let file = repo.path.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, content).unwrap();
    }
    git(&repo.path, &["init", "-q"]);
    git(&repo.path, &["add", "sub/inside/a.rs", "sub/outside/b.rs"]);
    git(
        &repo.path,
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
    git(&repo.path, &["sparse-checkout", "set", "sub/inside"]);
    let outside = repo.path.join("sub/outside/b.rs");
    assert!(!outside.exists());
    std::fs::create_dir_all(outside.parent().unwrap()).unwrap();
    std::fs::write(&outside, "pub fn beta() {}\n").unwrap();

    let sub = repo.path.join("sub");
    let nodes = [
        symbol("alpha", NodeKind::Function, "alpha", "inside/a.rs", 1),
        symbol("beta", NodeKind::Function, "beta", "outside/b.rs", 1),
    ];
    let files = [
        file_record("inside/a.rs", Language::Rust, 1),
        file_record("outside/b.rs", Language::Rust, 1),
    ];
    let writer = Store::open_writer(&database_path(&sub)).unwrap();
    let batch = StoreBatch {
        nodes: &nodes,
        edges: &[],
        references: &[],
        files: &files,
    };
    writer.finish_index_job(&batch, &[], 1_000).unwrap();
    writer.fill_search_counts().unwrap();
    writer.close().unwrap();

    let project = IndexedProject::open(&sub).unwrap();
    let args = json!({"pattern": "beta"}).as_object().unwrap().clone();
    let result = handle_grep(&project, &args, None);
    let text = &result.content[0].text;
    assert!(!result.is_error, "{text}");
    assert!(!text.contains("outside/b.rs"), "{text}");
    assert!(!text.contains("could not be read"), "{text}");
    let args = json!({"pattern": "alpha"}).as_object().unwrap().clone();
    let text = &handle_grep(&project, &args, None).content[0].text;
    assert!(text.contains("inside/a.rs"), "{text}");
}

#[test]
fn zit_stale_files_skips_skip_worktree_without_patterns() {
    let files = [file_record("outside/b.rs", Language::Rust, 1)];
    let fixture = TestProject::with_rows("skip-worktree-stale", &[], &[], &files, true);
    init_git(fixture.root());
    git(fixture.root(), &["update-index", "--skip-worktree", "outside/b.rs"]);
    std::fs::remove_file(fixture.root().join("outside/b.rs")).unwrap();
    assert!(!fixture.root().join(".git/info/sparse-checkout").exists());
    let stale = stale_files_with(fixture.open().file_source(), fixture.root(), &files);
    assert!(!stale.contains(&"outside/b.rs".to_string()), "{stale:?}");
}

#[test]
fn zit_stale_files_skips_left_out_paths() {
    let files = [
        file_record("inside/a.rs", Language::Rust, 1),
        file_record("outside/b.rs", Language::Rust, 1),
    ];
    let fixture = TestProject::with_rows("left-out-stale", &[], &[], &files, true);
    init_git(fixture.root());
    git(fixture.root(), &["sparse-checkout", "set", "inside"]);
    assert!(!fixture.root().join("outside/b.rs").exists());
    assert_eq!(stale_files_with(fixture.open().file_source(), fixture.root(), &files), vec!["inside/a.rs".to_string()]);
}

fn callers_unheld(partial: bool) {
    let fixture = project(partial);
    let args = json!({"symbol": "alpha"}).as_object().unwrap().clone();
    let result = handle_callers(&fixture.open(), &args, None);
    assert!(!result.is_error, "{:?}", result.content);
    let line = if partial {
        "May be missing edges: 1 file not in the index; 1 file differs on disk from the index: inside/a.rs"
    } else {
        "May be missing edges: 1 file differs on disk from the index: inside/a.rs"
    };
    assert!(result.content[0].text.ends_with(&format!("\n\n{line}\nStale: inside/a.rs\nIndex: no revision write 1")), "{}", result.content[0].text);
}
cases!(callers_unheld;
    zit_callers_unheld_sparse: true,
    zit_callers_unheld_full: false,
);

#[test]
fn zit_callers_missing_unheld_sparse() {
    let fixture = project(true);
    let args = json!({"symbol":"zzzqqq"});
    let result = handle_callers(&fixture.open(), args.as_object().unwrap(), None);
    assert!(!result.is_error, "{:?}", result.content);
    assert_eq!(result.content[0].text, concat!(
        "No symbol \"zzzqqq\" found in the index\n\n",
        "May be missing edges: 1 file not in the index\nIndex: no revision write 1"
    ));
}

#[test]
fn zit_orphans_unheld_sparse() {
    let fixture = project(true);
    let args = json!({"base":"HEAD"});
    let result = ::tool_orphans::handlers::orphans::handle_orphans(
        &fixture.open(), args.as_object().unwrap(), None,
    );
    assert!(!result.is_error, "{:?}", result.content);
    let text = &result.content[0].text;
    assert!(text.lines().any(|line| line == "May be missing edges: 1 file not in the index"), "{text}");
}

#[test]
fn zit_reachable_sparse_shape_follows_index_state() {
    let fixture = project(false);
    let p = fixture.open();
    assert!(!is_partial_index(&p));
    git(fixture.root(), &["sparse-checkout", "set", "inside"]);

    let args = json!({"symbol":"alpha", "format":"json"});
    let result = ::tool_orphans::handlers::reachable::answer_reachable(
        &p, args.as_object().unwrap(), None,
    );
    assert!(!result.is_error, "{:?}", result.content);
    let value: serde_json::Value = serde_json::from_str(&result.content[0].text).unwrap();
    assert_eq!(value["from_outside"], false, "{value}");
}

#[test]
fn zit_reachable_keeps_a_pending_store_error() {
    let fixture = project(false);
    let p = fixture.open();
    p.graph().record_error(::store::StoreError::ReadOnly);
    let args = json!({"symbol":"alpha", "format":"json"});
    let result = ::tool_orphans::handlers::reachable::answer_reachable(
        &p, args.as_object().unwrap(), None,
    );
    assert!(result.is_error, "{}", result.content[0].text);
    assert!(
        result.content[0].text.contains("Error: Tool execution failed: the index was opened for reading; writes need the builder"),
        "{}", result.content[0].text
    );
}

#[test]
fn zit_reachable_unheld_sparse() {
    let fixture = project(true);
    let args = json!({"symbol":"alpha", "format":"json"});
    let result = ::tool_orphans::handlers::reachable::answer_reachable(
        &fixture.open(), args.as_object().unwrap(), None,
    );
    assert!(!result.is_error, "{:?}", result.content);
    let value: serde_json::Value = serde_json::from_str(&result.content[0].text).unwrap();
    assert!(value["completeness"]["reasons"].as_array().unwrap().contains(&json!({
        "kind":"not-indexed", "detail":"1 file not in the index"
    })), "{value}");
}

fn detection(case: &str) {
    let dir = TempDir::new("partial-detection");
    let expected = match case {
        "plain" => false,
        "git-full" => {
            init_git(&dir.path);
            false
        }
        "git-sparse" => {
            init_git(&dir.path);
            git(&dir.path, &["sparse-checkout", "set", "inside"]);
            true
        }
        "git-sparse-all" => {
            init_git(&dir.path);
            git(&dir.path, &["sparse-checkout", "set", "inside", "outside"]);
            true
        }
        "git-disabled" => {
            init_git(&dir.path);
            git(&dir.path, &["sparse-checkout", "set", "inside"]);
            git(&dir.path, &["sparse-checkout", "disable"]);
            false
        }
        "jj-sparse" => {
            tree_state(&dir.path, &jj_field(3, &jj_field(1, b"inside")));
            true
        }
        "jj-full" => {
            tree_state(&dir.path, &jj_field(3, &jj_field(1, b"")));
            false
        }
        "jj-garbage" => {
            tree_state(&dir.path, &[0xff, 0xff]);
            false
        }
        _ => unreachable!(),
    };
    assert_eq!(is_partial_folder(&dir.path), expected, "{case}");
}
cases!(detection;
    partial_folder_detect_plain: "plain",
    partial_folder_detect_git_full: "git-full",
    partial_folder_detect_git_sparse: "git-sparse",
    partial_folder_detect_git_sparse_all: "git-sparse-all",
    partial_folder_detect_git_disabled: "git-disabled",
    partial_folder_detect_jj_sparse: "jj-sparse",
    partial_folder_detect_jj_full: "jj-full",
    partial_folder_detect_jj_garbage: "jj-garbage",
);

#[test]
fn partial_folder_index_answer_follows_state() {
    let fixture = project(false);
    let p = fixture.open();
    assert!(!is_partial_index(&p));

    git(fixture.root(), &["sparse-checkout", "set", "inside"]);
    assert!(is_partial_folder(fixture.root()));
    assert!(!is_partial_index(&p));

    let writer = Store::open_writer(&database_path(fixture.root())).unwrap();
    let writes = writer.write_count().unwrap();
    writer.begin_index_job(1000).unwrap();
    writer.finish_index_job(&StoreBatch::default(), &[], 1000).unwrap();
    assert_eq!(writer.write_count().unwrap(), writes + 1);
    assert!(is_partial_index(&p));
}

#[test]
fn partial_folder_is_partial_index_leaves_a_pending_error() {
    let fixture = project(false);
    let p = fixture.open();
    p.graph().record_error(::store::StoreError::ReadOnly);
    is_partial_index(&p);
    assert!(matches!(p.graph().take_error(), Some(::store::StoreError::ReadOnly)));
}

#[test]
fn partial_folder_answer_leaves_no_pending_error() {
    let fixture = project(false);
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let projects = Arc::new(OpenProjects::new(opener, None));
    let handle = projects.open_in(fixture.root(), None).unwrap();
    let call = ToolCall {
        project_path: fixture.root().to_path_buf(),
        focus: vec![],
        args: json!({"symbol": ""}).as_object().unwrap().clone(),
        anchor: RepoAnchor {
            launch_dir: fixture.root().to_path_buf(),
            root: fixture.root().to_path_buf(),
            common_dir: None,
        },
        projects,
    };
    ::tool_support::project::with_indexed_project(handle.as_ref(), |p| {
        p.graph().record_error(::store::StoreError::ReadOnly);
        let registry = tool_registry();
        let result = registry.get("reachable").unwrap().call(&call).unwrap();
        assert!(result.is_error, "{:?}", result.content);
        assert!(p.graph().take_error().is_none());
    }).unwrap();
}

fn outside_path(case: &str) {
    let no_patterns = matches!(case, "skip_worktree_no_patterns" | "deleted_no_patterns");
    let project = project(case != "full" && !no_patterns);
    if no_patterns {
        git(project.root(), &["update-index", "--skip-worktree", "outside/b.rs"]);
        assert!(!project.root().join(".git/info/sparse-checkout").exists());
        assert!(is_partial_folder(project.root()));
        let deleted = if case == "skip_worktree_no_patterns" {
            "outside/b.rs"
        } else {
            "inside/a.rs"
        };
        std::fs::remove_file(project.root().join(deleted)).unwrap();
    }
    if matches!(case, "deleted_held_covering" | "skip_worktree_patterns_hold") {
        git(project.root(), &["sparse-checkout", "set", "inside", "outside"]);
    }
    if case == "skip_worktree_patterns_hold" {
        git(project.root(), &["update-index", "--skip-worktree", "outside/b.rs"]);
        std::fs::remove_file(project.root().join("outside/b.rs")).unwrap();
    }
    if matches!(case, "deleted_held" | "deleted_held_covering") {
        std::fs::remove_file(project.root().join("inside/a.rs")).unwrap();
    }
    let path = match case {
        "absolute" => project
            .root()
            .join("outside/b.rs")
            .to_string_lossy()
            .into_owned(),
        "backslash" => "outside\\b.rs".into(),
        "dot" => "./outside/b.rs".into(),
        "slash" => "/outside/b.rs".into(),
        "trailing_slash" => "outside/".into(),
        "empty_part" => "outside//b.rs".into(),
        "dot_part" => "outside/./b.rs".into(),
        "dot_dot" => "outside/../outside/b.rs".into(),
        "untracked" => "outside/c.rs".into(),
        "partial_component" => "outs".into(),
        "present" => "inside/notes.md".into(),
        "deleted_held" | "deleted_held_covering" | "deleted_no_patterns" => "inside/a.rs".into(),
        "nowhere" => "nowhere/x.rs".into(),
        _ => "outside/b.rs".into(),
    };
    assert_eq!(
        is_outside_folder(project.root(), &path),
        !matches!(
            case,
            "present" | "full" | "nowhere" | "untracked" | "partial_component" | "dot_dot"
                | "deleted_held" | "deleted_held_covering" | "deleted_no_patterns"
        ),
        "{case}"
    );
}
cases!(outside_path;
    partial_folder_outside_relative: "relative",
    partial_folder_outside_absolute: "absolute",
    partial_folder_outside_backslash: "backslash",
    partial_folder_outside_dot: "dot",
    partial_folder_outside_slash: "slash",
    partial_folder_outside_trailing_slash: "trailing_slash",
    partial_folder_outside_empty_part: "empty_part",
    partial_folder_outside_dot_part: "dot_part",
    partial_folder_outside_dot_dot: "dot_dot",
    partial_folder_outside_untracked: "untracked",
    partial_folder_outside_partial_component: "partial_component",
    partial_folder_outside_present: "present",
    partial_folder_outside_deleted_held: "deleted_held",
    partial_folder_outside_deleted_held_covering: "deleted_held_covering",
    partial_folder_outside_skip_worktree_no_patterns: "skip_worktree_no_patterns",
    partial_folder_outside_skip_worktree_patterns_hold: "skip_worktree_patterns_hold",
    partial_folder_outside_deleted_no_patterns: "deleted_no_patterns",
    partial_folder_outside_full: "full",
    partial_folder_outside_nowhere: "nowhere",
);

fn colocated_jj_outside_path((path, expected): (&str, bool)) {
    let dir = TempDir::new("colocated-jj-outside");
    init_git(&dir.path);
    tree_state(&dir.path, &jj_field(3, &jj_field(1, b"inside")));
    std::fs::remove_file(dir.path.join(path)).unwrap();
    assert_eq!(is_outside_folder(&dir.path, path), expected, "{path}");
}

cases!(colocated_jj_outside_path;
    partial_folder_colocated_jj_outside_deleted: ("outside/b.rs", true),
    partial_folder_colocated_jj_held_deleted: ("inside/a.rs", false),
);

#[test]
fn partial_folder_colocated_jj_held_prefix_ancestor_deleted() {
    let dir = TempDir::new("colocated-jj-held-ancestor");
    init_git(&dir.path);
    std::fs::create_dir_all(dir.path.join("nest/deep")).unwrap();
    std::fs::write(dir.path.join("nest/deep/c.rs"), "pub fn gamma() {}\n").unwrap();
    git(&dir.path, &["add", "nest/deep/c.rs"]);
    git(&dir.path, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "nested fixture"]);
    tree_state(&dir.path, &jj_field(3, &jj_field(1, b"nest/deep")));
    std::fs::remove_dir_all(dir.path.join("nest")).unwrap();
    assert!(!is_outside_folder(&dir.path, "nest"));
}

// A folder with no repository entry of its own (jj-only, or nested in a git repository) calls nothing outside: git
// would answer from the enclosing repository, whose paths are not the folder's.
fn jj_only_path(path: &str) {
    let dir = TempDir::new("partial-jj-outside");
    let root = if path == "nested" {
        init_git(&dir.path);
        let sub = dir.path.join("sub");
        std::fs::create_dir_all(sub.join("outside")).unwrap();
        std::fs::write(sub.join("outside/b.rs"), "pub fn nested() {}\n").unwrap();
        git(&dir.path, &["add", "sub/outside/b.rs"]);
        git(
            &dir.path,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
                "commit",
                "-qm",
                "nested fixture",
            ],
        );
        std::fs::remove_file(sub.join("outside/b.rs")).unwrap();
        sub
    } else {
        dir.path.clone()
    };
    tree_state(&root, &jj_field(3, &jj_field(1, b"inside")));
    let query = if path == "nested" { "outside/b.rs" } else { path };
    assert!(!is_outside_folder(&root, query), "{path}");
}
cases!(jj_only_path;
    partial_folder_jj_outside_not_called_outside: "outside/b.rs",
    partial_folder_jj_nowhere_not_called_outside: "nowhere/x.rs",
    partial_folder_jj_nested_git_not_called_outside: "nested",
);

fn shared_answer(case: &str) {
    let fixture = project(!matches!(case, "full" | "index-full"));
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let call = ToolCall {
        project_path: fixture.root().to_path_buf(),
        focus: vec![],
        args: if case == "index-checkpoint" { json!({"checkpoint": true}) } else { json!({}) }
            .as_object().unwrap().clone(),
        anchor: RepoAnchor {
            launch_dir: fixture.root().to_path_buf(),
            root: fixture.root().to_path_buf(),
            common_dir: None,
        },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    let tool = ProjectTool {
        name: "files",
        definition: files_definition,
        answer: handle_files,
        worktree_notice: false,
    };
    let mut answer = ToolResult::text(if case.starts_with("index-") {
        "body\nIndex: a write 1\nIndex: b write 2"
    } else {
        "answer\nwith bytes"
    });
    if case == "partial" {
        answer
            .content
            .push(ToolResult::text("second item").content.remove(0));
    }
    if case == "error" {
        answer.is_error = true;
    }
    let result = tool
        .call_with_answer(&call, false, |_, _, _| answer.clone())
        .unwrap();
    if case == "index-checkpoint" {
        assert_eq!(result.content.len(), 1);
        assert!(result.content[0].text.starts_with(&format!(
            "body\n\n{PARTIAL_INDEX_SIGN}\n\nIndex: a write 1\nIndex: b write 2\n\nCheckpoint:"
        )), "{}", result.content[0].text);
        return;
    }
    let mut expected = answer;
    if case == "partial" {
        expected
            .content
            .push(ToolResult::text(PARTIAL_INDEX_SIGN).content.remove(0));
    } else if case == "index-partial" {
        expected.content[0].text = format!(
            "body\n\n{PARTIAL_INDEX_SIGN}\n\nIndex: a write 1\nIndex: b write 2"
        );
    }
    assert_eq!(result, expected, "{case}");
}
cases!(shared_answer;
    partial_folder_answer_partial: "partial",
    partial_folder_answer_full: "full",
    partial_folder_answer_error: "error",
    partial_folder_answer_index_partial: "index-partial",
    partial_folder_answer_index_full: "index-full",
    partial_folder_answer_index_checkpoint: "index-checkpoint",
);

fn handler_index_answer(case: &str) {
    let fixture = project(true);
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let call = ToolCall {
        project_path: fixture.root().to_path_buf(),
        focus: vec![],
        args: match case {
            "explore" | "search" => json!({"query": "alpha"}),
            "grep" => json!({"pattern": "alpha"}),
            "node" | "impact" | "callers" | "callees" => json!({"symbol": "alpha"}),
            "files" | "suspects" | "status" => json!({}),
            "blast" | "orphans" => json!({"base": "HEAD"}),
            _ => unreachable!(),
        }.as_object().unwrap().clone(),
        anchor: RepoAnchor {
            launch_dir: fixture.root().to_path_buf(),
            root: fixture.root().to_path_buf(),
            common_dir: None,
        },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    let tool = ProjectTool {
        name: "files",
        definition: files_definition,
        answer: handle_files,
        worktree_notice: false,
    };
    let result = if case == "suspects" {
        tool_registry().get("suspects").unwrap().call(&call)
    } else { tool.call_with_answer(&call, false, |project, args, mismatch| match case {
        "explore" => handle_explore(project, args, mismatch),
        "node" => ::tool_node::handlers::node::handle_node(project, args, mismatch),
        "blast" => ::tool_blast::handlers::blast::handle_blast(project, args, mismatch),
        "orphans" => ::tool_orphans::handlers::orphans::handle_orphans(project, args, mismatch),
        "grep" => handle_grep(project, args, mismatch),
        "files" => handle_files(project, args, mismatch),
        "search" => ::tool_nav::handlers::search::handle_search(project, args, mismatch),
        "impact" => handle_impact(project, args, mismatch),
        "status" => handle_status(project, args, mismatch, StatusLineage::NotRead),
        "callers" => handle_callers(project, args, mismatch),
        "callees" => ::tool_nav::handlers::callees::handle_callees(project, args, mismatch),
        _ => unreachable!(),
    }) }.unwrap();
    assert!(!result.is_error, "{case}: {:?}", result.content);
    assert!(result.content.iter().all(|item| item.text != PARTIAL_INDEX_SIGN), "{case}: {:?}", result.content);
    let text = &result.content[0].text;
    let (before, tail) = text.split_once(&format!("\n\n{PARTIAL_INDEX_SIGN}\n\n"))
        .unwrap_or_else(|| panic!("{case}: {text}"));
    assert!(before.lines().all(|line| !line.starts_with("Stale: ")
        && !line.starts_with("Folder: ") && !line.starts_with("Index: ")), "{case}: {text}");
    let mut lines = tail.lines()
        .skip_while(|line| line.starts_with("Stale: ") || line.starts_with("Folder: "))
        .peekable();
    assert!(lines.peek().is_some() && lines.all(|line| {
        line.starts_with("Index: ") && line.rsplit_once(" write ")
            .is_some_and(|(_, digits)| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
    }), "{case}: {tail}");
}
cases!(handler_index_answer;
    partial_folder_explore_index_last: "explore",
    partial_folder_node_index_last: "node",
    partial_folder_blast_index_last: "blast",
    partial_folder_orphans_index_last: "orphans",
    partial_folder_grep_index_last: "grep",
    partial_folder_files_index_last: "files",
    partial_folder_search_index_last: "search",
    partial_folder_impact_index_last: "impact",
    partial_folder_suspects_index_last: "suspects",
    partial_folder_status_index_last: "status",
    partial_folder_callers_index_last: "callers",
    partial_folder_callees_index_last: "callees",
);

fn zit_partial_index_layered_sparse_no_sign(case: &str) {
    let (base, top) = layered_sparse();
    let base_root = base.root().to_path_buf();
    let opener: ProjectOpener = Arc::new(move |root: &Path| {
        open_indexed_project_over(root, &[base_root.clone()])
    });
    let call = ToolCall {
        project_path: top.path.clone(),
        focus: vec![],
        args: match case {
            "explore" => json!({"query": "alpha"}),
            "node" => json!({"symbol": "alpha"}),
            _ => unreachable!(),
        }.as_object().unwrap().clone(),
        anchor: RepoAnchor {
            launch_dir: top.path.clone(),
            root: top.path.clone(),
            common_dir: None,
        },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    let tool = ProjectTool {
        name: "files",
        definition: files_definition,
        answer: handle_files,
        worktree_notice: false,
    };
    let result = tool.call_with_answer(&call, false, |project, args, mismatch| match case {
        "explore" => handle_explore(project, args, mismatch),
        "node" => ::tool_node::handlers::node::handle_node(project, args, mismatch),
        _ => unreachable!(),
    }).unwrap();
    assert!(!result.is_error, "{case}: {:?}", result.content);
    assert!(result.content[0].text.contains("alpha"), "{case}: {:?}", result.content);
    assert!(result.content.iter().all(|item| item.text != PARTIAL_INDEX_SIGN), "{case}: {:?}", result.content);
    assert!(!result.content[0].text.contains(PARTIAL_INDEX_SIGN), "{case}: {:?}", result.content);
}
cases!(zit_partial_index_layered_sparse_no_sign;
    zit_partial_index_layered_sparse_no_sign_explore: "explore",
    zit_partial_index_layered_sparse_no_sign_node: "node",
);

#[test]
fn zit_layered_sparse_node_code_of_left_out_path_comes_from_head() {
    let nodes = [symbol("beta", NodeKind::Function, "beta", "outside/b.rs", 1)];
    let files = [file_record("outside/b.rs", Language::Rust, 1)];
    let base = TestProject::with_rows("layered-sparse-node", &nodes, &[], &files, true);
    init_git(base.root());
    let (base, top) = layered_sparse_over(base);
    assert!(!top.path.join("outside/b.rs").exists());
    let base_root = base.root().to_path_buf();
    let opener: ProjectOpener = Arc::new(move |root: &Path| {
        open_indexed_project_over(root, &[base_root.clone()])
    });
    let call = ToolCall {
        project_path: top.path.clone(),
        focus: vec![],
        args: json!({"symbol": "beta", "includeCode": true}).as_object().unwrap().clone(),
        anchor: RepoAnchor {
            launch_dir: top.path.clone(),
            root: top.path.clone(),
            common_dir: None,
        },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    let tool = ProjectTool {
        name: "files",
        definition: files_definition,
        answer: handle_files,
        worktree_notice: false,
    };
    let result = tool.call_with_answer(&call, false, ::tool_node::handlers::node::handle_node).unwrap();
    assert!(!result.is_error, "{:?}", result.content);
    let text = &result.content[0].text;
    assert!(text.contains("pub fn beta() {}"), "{text}");
}

#[test]
fn zit_outside_layered_sparse_not_outside() {
    let (base, top) = layered_sparse();
    let project = IndexedProject::open_overlay(&top.path, &[base.root().to_path_buf()]).unwrap();
    let result = handle_file_view(&project, "outside/b.rs", None, None, false);
    assert!(!result.is_error, "{:?}", result.content);
    let text = &result.content[0].text;
    assert!(text.starts_with("No indexed file matches \"outside/b.rs\". Ting indexes source files; configs/docs it doesn't parse won't appear — Read those directly."), "{text}");
    assert!(!text.contains(&outside_folder_text("outside/b.rs")), "{text}");
}

fn file_view(case: &str) {
    let fixture = project(case != "full");
    let path = match case {
        "line" => "outside/b.rs:3",
        "present" => "inside/notes.md",
        "nowhere" => "nowhere/x.rs",
        _ => "outside/b.rs",
    };
    let result = handle_file_view(&fixture.open(), path, None, None, false);
    assert!(!result.is_error);
    let text = &result.content[0].text;
    if matches!(case, "present" | "full" | "nowhere") {
        assert_eq!(
            text,
            &format!("No indexed file matches \"{path}\". Ting indexes source files; configs/docs it doesn't parse won't appear — Read those directly.\n\nIndex: no revision write 1"),
            "{case}"
        );
    } else {
        assert_eq!(text, &format!("{}\n\nIndex: no revision write 1", outside_folder_text("outside/b.rs")), "{case}");
    }
}
cases!(file_view;
    partial_folder_node_outside: "outside",
    partial_folder_node_line: "line",
    partial_folder_node_present_unindexed: "present",
    partial_folder_node_full_miss: "full",
    partial_folder_node_nowhere_miss: "nowhere",
);

#[test]
fn partial_folder_files_outside() {
    let fixture = project(true);
    let args = json!({"path": "outside"}).as_object().unwrap().clone();
    let result = handle_files(&fixture.open(), &args, None);
    assert!(!result.is_error);
    assert_eq!(result.content[0].text, format!("{}\n\nIndex: no revision write 1", outside_folder_text("outside")));
}

#[test]
fn partial_folder_grep_outside() {
    let fixture = project(true);
    let args = json!({"pattern": "alpha", "in": "outside"})
        .as_object()
        .unwrap()
        .clone();
    let result = handle_grep(&fixture.open(), &args, None);
    assert!(!result.is_error);
    assert_eq!(result.content[0].text, format!("{}\n\nIndex: no revision write 1", outside_folder_text("outside")));
}

fn symbol_answer(case: &str) {
    let fixture = project(true);
    let args = json!({"symbol": "alpha", "file": "outside/b.rs"})
        .as_object()
        .unwrap()
        .clone();
    let project = fixture.open();
    let result = match case {
        "callers" => handle_callers(&project, &args, None),
        "impact" => handle_impact(&project, &args, None),
        _ => unreachable!(),
    };
    assert!(!result.is_error);
    let text = &result.content[0].text;
    assert!(
        text.contains(&outside_folder_text("outside/b.rs")),
        "{case}: {text}"
    );
    assert!(!text.contains("no definition of"), "{case}: {text}");
}
cases!(symbol_answer;
    partial_folder_callers_outside: "callers",
    partial_folder_impact_outside: "impact",
);

#[test]
fn partial_folder_explore_outside() {
    let fixture = project(true);
    let args = json!({"query": "outside/b.rs"})
        .as_object()
        .unwrap()
        .clone();
    let result = handle_explore(&fixture.open(), &args, None);
    assert!(!result.is_error);
    let text = &result.content[0].text;
    assert!(
        text.contains(&outside_folder_text("outside/b.rs")),
        "{text}"
    );
    assert!(!text.contains("No indexed file uniquely matches"), "{text}");
}
