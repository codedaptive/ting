use super::*;

pub(super) fn outside_path(case: &str) {
    let project = project(case != "full");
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
        "nowhere" => "nowhere/x.rs".into(),
        _ => "outside/b.rs".into(),
    };
    assert_eq!(
        is_outside_folder(&shared_git::default_vcs(), &source_files::DiskSource, project.root(), &path),
        !matches!(
            case,
            "present" | "full" | "nowhere" | "untracked" | "partial_component" | "dot_dot"
        ),
        "{case}"
    );
}

// A folder with no repository entry of its own (jj-only, or nested in a git repository) calls nothing outside: git
// would answer from the enclosing repository, whose paths are not the folder's.
pub(super) fn jj_only_path(path: &str) {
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
    assert!(!is_outside_folder(&shared_git::default_vcs(), &source_files::DiskSource, &root, query), "{path}");
}

pub(super) fn shared_answer(case: &str) {
    let fixture = project(case != "full");
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let call = ToolCall {
        project_path: fixture.root().to_path_buf(),
        focus: vec![],
        args: json!({}).as_object().unwrap().clone(),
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
    let mut answer = ToolResult::text("answer\nwith bytes");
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
    let mut expected = answer;
    if case == "partial" {
        expected
            .content
            .push(ToolResult::text(PARTIAL_INDEX_SIGN).content.remove(0));
    }
    assert_eq!(result, expected, "{case}");
}
