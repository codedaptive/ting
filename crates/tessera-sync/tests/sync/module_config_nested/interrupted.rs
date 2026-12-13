use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_cancelled_sync_does_not_spend_a_new_nested_config_snapshot", move || {
        let index = indexed("nested-cancel-14292", false);
        let before = raw(&index);
        add_nested(&index);
        let cancel = AtomicBool::new(true);
        let changes = ChangeSet {
            changed: vec![CONFIG.into(), BASE.into()],
            ..ChangeSet::default()
        };
        let result = sync_paths(
            &index.root,
            &index.store,
            &changes,
            &options(),
            None,
            &mut NoSearchSink,
            &mut |_| {},
            Some(&cancel),
        )
        .unwrap();
        assert!(result.cancelled && !result.success, "{result:?}");
        assert!(matches!(
            result.extraction.resolution,
            ResolutionOutcome::NotRun { .. }
        ));
        assert_eq!(raw(&index), before);
        target(&index, "apps/web/main.ts", "web", "fallback/choice.ts");
    });

    cases.check("rit_resolution_off_sync_does_not_spend_a_new_nested_config_snapshot", move || {
        let index = indexed("nested-off-14292", false);
        let before = raw(&index);
        add_nested(&index);
        let changes = ChangeSet {
            changed: vec![CONFIG.into(), BASE.into()],
            ..ChangeSet::default()
        };
        let options = IndexOptions {
            resolve: false,
            ..options()
        };
        let result = sync_paths(
            &index.root,
            &index.store,
            &changes,
            &options,
            None,
            &mut NoSearchSink,
            &mut |_| {},
            None,
        )
        .unwrap();
        assert!(result.success && !result.cancelled, "{result:?}");
        assert!(matches!(
            result.extraction.resolution,
            ResolutionOutcome::NotRun { .. }
        ));
        assert_eq!(raw(&index), before);
        target(&index, "apps/web/main.ts", "web", "fallback/choice.ts");
    });

    cases.check("rit_failed_real_resolution_does_not_post_stamp_the_new_nested_config", move || {
        let index = indexed("nested-failure-14292", false);
        let before = raw(&index);
        add_nested(&index);
        index.write(
            "apps/web/main.ts",
            &format!("{WEB}// force a real resolution write\n"),
        );
        // Fault only this fixture's actual SQLite persistence at the public resolving boundary. No graph rows are invented.
        let db = rusqlite::Connection::open(index.store.path()).unwrap();
        let mut injected = false;
        let mut progress = |p: &::index_types::IndexProgress| {
            if p.phase == IndexPhase::Resolving && !injected {
                db.execute_batch("CREATE TRIGGER rit_reject_nested_call BEFORE INSERT ON edges WHEN NEW.kind = 'calls' BEGIN SELECT RAISE(ABORT, 'rit nested resolution refused'); END;").unwrap();
                injected = true;
            }
        };
        let changes = ChangeSet {
            changed: vec![CONFIG.into(), BASE.into(), "apps/web/main.ts".into()],
            ..ChangeSet::default()
        };
        let result = sync_paths(
            &index.root,
            &index.store,
            &changes,
            &options(),
            None,
            &mut NoSearchSink,
            &mut progress,
            None,
        )
        .unwrap();
        assert!(injected, "failure reached actual resolver persistence");
        assert!(!result.cancelled && !result.success, "{result:?}");
        assert!(
            matches!(result.extraction.resolution, ResolutionOutcome::Failed { ref error } if error.contains("rit nested resolution refused")),
            "{result:?}"
        );
        assert_eq!(raw(&index), before);
        assert!(
            index.store.counts().unwrap().pending_references > 0,
            "failed real references remain retryable"
        );
    });
}
