use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_an_edit_an_add_and_a_delete_sync_to_what_a_cold_build_of_the_final_tree_stores", move || {
        let tree = temp_tree("sync-engine");
        let root = tree.root.join("repo");
        repository(&root);
        let db = tree.root.join("index.db");
        let store = build(&root, &db);
        change(&root);
        change_callers(&root);
        let reader = Store::open_reader(&db).unwrap();
        let mut sink = CommittedView { calls: RecordingSearchSink::default(), reader, seen_at_begin: None };
        let result = sync_repo(&root, &store, &batched(), &mut sink, &mut |_| {}, None).unwrap();

        assert!(result.success && result.warnings.is_empty(), "{result:?}");
        assert_eq!(result.added, ["tools/run.py"]);
        assert_eq!(result.modified, ["src/greet.rs", "src/helper.rs", "web/app.ts"]);
        assert_eq!(result.removed, ["Sources/App/Model.swift"]);
        assert_eq!(result.unchanged, 1);
        let cold = build(&root, &tree.root.join("cold.db"));
        assert_eq!(snapshot(&store), snapshot(&cold));

        let ids = |path: &str| store.nodes_by_file(path).unwrap().into_iter().map(|n| n.id).collect::<Vec<_>>();
        let replaced = ["tools/run.py", "src/greet.rs", "src/helper.rs", "web/app.ts"];
        let mut expected = vec![SinkCall::Begin];
        expected.extend(replaced.iter().map(|path| SinkCall::ReplaceFile { path: (*path).into(), node_ids: ids(path) }));
        expected.extend([
            SinkCall::RemoveFile { path: "Sources/App/Model.swift".into() },
            SinkCall::Stamp { revision: store.content_revision().unwrap() },
            SinkCall::Commit,
        ]);
        assert_eq!(sink.calls.calls, expected);
        assert_eq!(sink.seen_at_begin, Some(cold.file_hashes().unwrap()), "the batch starts after the store's commits");
    });

    cases.check("rit_named_paths_sync_only_what_changed_and_an_unchanged_one_costs_no_work", move || {
        let tree = temp_tree("sync-engine-paths");
        let root = tree.root.join("repo");
        repository(&root);
        let store = build(&root, &tree.root.join("index.db"));
        let helper_before = store.nodes_by_file("src/helper.rs").unwrap();
        change(&root);
        let changes = ChangeSet {
            added: vec!["tools/run.py".into()],
            changed: vec!["web/app.ts".into(), "src/helper.rs".into()],
            removed: vec!["Sources/App/Model.swift".into()],
            full_rescan: false,
        };
        let later = IndexOptions { indexed_at: Some(2_000), ..options() };
        let mut sink = RecordingSearchSink::default();
        let result = sync_paths(&root, &store, &changes, &later, None, &mut sink, &mut |_| {}, None).unwrap();

        assert!(result.success, "{result:?}");
        assert_eq!((result.files_checked, result.unchanged), (4, 1));
        assert_eq!((result.added.len(), result.modified.len(), result.removed.len()), (1, 1, 1));
        assert_eq!(result.extraction.files_discovered, 2, "only the added and the edited file are extracted");
        assert_eq!(store.file_by_path("src/helper.rs").unwrap().unwrap().indexed_at, 1_000);
        assert_eq!(store.nodes_by_file("src/helper.rs").unwrap(), helper_before);
        assert!(!sink.calls.iter().any(|c| matches!(c, SinkCall::ReplaceFile { path, .. } if path == "src/helper.rs")));
        assert_eq!(store.file_by_path("web/app.ts").unwrap().unwrap().indexed_at, 2_000);
    });

    cases.check("rit_in_a_git_repository_a_whole_tree_sync_stamps_head_and_keeps_the_uncommitted_paths", move || {
        let tree = temp_tree("sync-engine-git");
        let root = tree.root.join("repo");
        repository(&root);
        git(&root, &["init", "-q"]);
        git(&root, &["add", "."]);
        git(&root, &["commit", "-q", "-m", "first"]);
        let head = git(&root, &["rev-parse", "HEAD"]);
        let store = build(&root, &tree.root.join("index.db"));
        change(&root);
        let vcs = GitVcs::default();
        let options = IndexOptions { git: Some(&vcs), ..options() };
        let result = sync_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head.clone()));
        let expected = format!(r#"{{"commit":"{head}","paths":["Sources/App/Model.swift","tools/run.py","web/app.ts"]}}"#);
        assert_eq!(store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap(), Some(expected));
    });
}
