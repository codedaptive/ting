use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_first_sync_records_a_snapshot_and_reopens_nothing", move || {
        let root = TempDir::new("config-first-sync-public");
        let store = Store::open_writer(&root.join("index.db")).unwrap();
        let nodes = [hand_node("a", "a.rs"), hand_node("b", "b.rs")];
        let metadata = serde_json::json!({"refName": "b", "refKind": "calls"}).as_object().unwrap().clone();
        let edges = [Edge { source: "a".into(), target: "b".into(), kind: EdgeKind::Calls,
            metadata: Some(metadata), line: Some(1), column: Some(0), provenance: None }];
        store.write_batch(&StoreBatch { nodes: &nodes, edges: &edges, ..StoreBatch::default() }).unwrap();
        put(&root, "tsconfig.json", CONFIG_A);
        assert_eq!(store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap(), None);
        let before = store.counts().unwrap();
        assert_eq!(before.edges, 1);
        assert_eq!(before.pending_references, 0);
        let result = sync_paths(&root, &store, &ChangeSet::default(), &IndexOptions::default(), None,
            &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success);
        assert!(matches!(result.extraction.resolution, ResolutionOutcome::NotRun { .. }), "{:?}", result.extraction.resolution);
        let snapshot: serde_json::Value = serde_json::from_str(&store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap().unwrap()).unwrap();
        assert!(snapshot["tsconfig.json"].as_str().is_some_and(|value| value != "absent"));
        assert_ne!(store.metadata(SYNTHESIS_PENDING_KEY).unwrap().as_deref(), Some("1"));
        let after = store.counts().unwrap();
        assert_eq!(after.edges, before.edges);
        assert_eq!(after.pending_references, 0);
    });

    cases.check("rit_a_moved_config_reopens_the_language_and_marks_synthesis", move || {
        let (root, store) = project("config-step-reopen-public");
        assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
        let before = store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap().unwrap();
        put(&root, "tsconfig.json", CONFIG_B);
        let mut observed = None;
        let result = sync_paths(&root, &store, &ChangeSet::default(), &IndexOptions::default(), None,
            &mut NoSearchSink, &mut |progress| {
                if progress.phase == IndexPhase::Resolving && observed.is_none() {
                    observed = Some((store.metadata(SYNTHESIS_PENDING_KEY).unwrap(),
                        store.counts().unwrap().pending_references, info_targets(&store),
                        store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap().unwrap()));
                }
            }, None).unwrap();
        assert!(result.success);
        let (pending, references, targets, snapshot) = observed.expect("resolution progress must fire");
        assert_eq!(pending.as_deref(), Some("1"));
        assert!(references > 0);
        assert!(targets.is_empty());
        assert_eq!(snapshot, before);
        assert_ne!(store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap().unwrap(), before);
    });

    cases.check("zit_freshness_u1b_interrupted_config_sync_reopens_and_resolves_on_retry", move || {
        let (root, store) = project("config-interrupted-retry");
        assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
        put(&root, "tsconfig.json", CONFIG_B);
        let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            sync_paths(&root, &store, &ChangeSet::default(), &IndexOptions::default(), None,
                &mut NoSearchSink, &mut |progress| {
                    if progress.phase == IndexPhase::Resolving {
                        panic!("stop before resolution");
                    }
                }, None).unwrap();
        }));
        assert!(stopped.is_err(), "resolution progress must fire");
        let result = sync_config(&root, &store);
        assert!(matches!(result.extraction.resolution, ResolutionOutcome::Ran(_)), "{:?}", result.extraction.resolution);
        assert_eq!(info_targets(&store), [("packages/b/logger.ts".into(), "Logger::info".into())]);
    });

    cases.check("rit_config_only_sync_reopens_alias_callers", move || {
        let (root, store) = project("config-only-alias");
        assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
        put(&root, "tsconfig.json", CONFIG_B);
        let result = sync_config(&root, &store);
        assert_eq!(info_targets(&store), [("packages/b/logger.ts".into(), "Logger::info".into())]);
        assert!(matches!(result.extraction.resolution, ResolutionOutcome::Ran(_)), "{:?}", result.extraction.resolution);
    });

    cases.check("rit_a_config_change_seen_with_resolution_off_waits_for_a_resolving_sync", move || {
        let (root, store) = project("config-resolve-off");
        assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
        put(&root, "tsconfig.json", CONFIG_B);
        let changes = ChangeSet { changed: vec!["tsconfig.json".into()], ..ChangeSet::default() };
        let options = IndexOptions { resolve: false, ..IndexOptions::default() };
        let result = sync_paths(&root, &store, &changes, &options, None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success);
        assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
        let result = sync_config(&root, &store);
        assert_eq!(info_targets(&store), [("packages/b/logger.ts".into(), "Logger::info".into())]);
        assert!(matches!(result.extraction.resolution, ResolutionOutcome::Ran(_)), "{:?}", result.extraction.resolution);
    });

    cases.check("rit_config_edit_outside_paths_reopens_nothing", move || {
        let (root, store) = project("config-only-strict");
        assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
        put(&root, "tsconfig.json", CONFIG_STRICT);
        let result = sync_config(&root, &store);
        assert!(matches!(result.extraction.resolution, ResolutionOutcome::NotRun { .. }), "{:?}", result.extraction.resolution);
        assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
    });
}
