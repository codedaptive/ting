use tool_protocol::Projects;
use super::*;

pub(super) fn detection(case: &str) {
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
            false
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
    assert_eq!(is_partial_folder(&shared_git::default_vcs(), &source_files::DiskSource, &dir.path), expected, "{case}");
}

pub(super) fn partial_folder_index_answer_follows_state() {
    let fixture = project(false);
    let p = fixture.open();
    assert!(!is_partial_index(&p));

    git(fixture.root(), &["sparse-checkout", "set", "inside"]);
    assert!(is_partial_folder(&shared_git::default_vcs(), &source_files::DiskSource, fixture.root()));
    assert!(!is_partial_index(&p));

    let writer = Store::open_writer(&database_path(fixture.root())).unwrap();
    let writes = writer.write_count().unwrap();
    writer.begin_index_job(1000).unwrap();
    writer.finish_index_job(&StoreBatch::default(), &[], 1000).unwrap();
    assert_eq!(writer.write_count().unwrap(), writes + 1);
    assert!(is_partial_index(&p));
}

pub(super) fn partial_folder_is_partial_index_leaves_a_pending_error() {
    let fixture = project(false);
    let p = fixture.open();
    p.graph().record_error(::store_kit::StoreError::ReadOnly);
    is_partial_index(&p);
    assert!(matches!(p.graph().take_error(), Some(::store_kit::StoreError::ReadOnly)));
}

pub(super) fn partial_folder_answer_leaves_no_pending_error() {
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
    handle.answer(|p| {
        p.record_error(::store_kit::StoreError::ReadOnly.into());
        let registry = tool_registry();
        let result = registry.get("reachable").unwrap().call(&call).unwrap();
        assert!(result.is_error, "{:?}", result.content);
        assert!(p.take_error().is_none());
    });
}
