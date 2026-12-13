use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_cold_index_resolver_stamps_nested_extends_and_first_sync_reopens_nothing", move || {
        let index = indexed("nested-cold-14292", true);
        let before = raw(&index);
        let entries = snapshot(&index);
        for key in [CONFIG, BASE] {
            assert_eq!(
                entries
                    .get(key)
                    .expect("cold build stamps the nested alias walk")
                    .len(),
                16
            );
        }
        let before_edges = edges(&index);
        not_reopened(&sync(&index, &[]));
        assert_eq!(raw(&index), before);
        assert_eq!(edges(&index), before_edges);
    });

    cases.check("rit_sync_resolver_adds_nested_snapshot_keys_that_the_cold_index_never_saw", move || {
        let index = resolved_after_cold("nested-post-sync-14292");
        let before = raw(&index);
        let before_edges = edges(&index);
        not_reopened(&sync(&index, &[]));
        assert_eq!(raw(&index), before);
        assert_eq!(edges(&index), before_edges);
    });

    cases.check("rit_nested_paths_edit_reopens_the_language_and_rebinds_the_unchanged_importer", move || {
        let index = resolved_after_cold("nested-paths-14292");
        let source = std::fs::read_to_string(index.root.join("apps/web/main.ts")).unwrap();
        let before = snapshot(&index);
        index.write(BASE, B);
        let result = sync(&index, &[BASE]);
        assert!(
            result.added.is_empty() && result.modified.is_empty() && result.removed.is_empty(),
            "{result:?}"
        );
        assert_eq!(result.extraction.files_indexed, 0);
        assert!(
            matches!(result.extraction.resolution, ResolutionOutcome::Ran(ref run) if run.stats.resolved > 0),
            "{result:?}"
        );
        target(&index, "apps/web/main.ts", "web", "apps/web/b/choice.ts");
        assert_eq!(
            std::fs::read_to_string(index.root.join("apps/web/main.ts")).unwrap(),
            source
        );
        assert_ne!(snapshot(&index)[BASE], before[BASE]);
        assert_eq!(snapshot(&index)[CONFIG], before[CONFIG]);
    });

    cases.check("rit_nested_strict_edit_preserves_the_snapshot_and_real_resolved_edges", move || {
        let index = resolved_after_cold("nested-strict-14292");
        let before = raw(&index);
        let before_edges = edges(&index);
        index.write(BASE, STRICT);
        not_reopened(&sync(&index, &[BASE]));
        assert_eq!(raw(&index), before);
        assert_eq!(edges(&index), before_edges);
        target(&index, "apps/web/main.ts", "web", "apps/web/a/choice.ts");
    });

    cases.check("rit_new_admin_jsconfig_is_post_stamped_without_reopening_existing_web_edges", move || {
        let index = resolved_after_cold("nested-admin-14292");
        let before_edges = edges(&index);
        assert!(!snapshot(&index).contains_key("apps/admin/jsconfig.json"));
        // Reuse an existing declaration: adding another `choose` would independently exercise symbol-name rebind.
        index.write(
            "apps/admin/jsconfig.json",
            r#"{"compilerOptions":{"baseUrl":".","paths":{"@local/*":["../web/b/*"]}}}"#,
        );
        index.write(
            "apps/admin/main.js",
            "import { choose } from '@local/choice';\nexport function admin() {\n choose();\n}\n",
        );
        let result = sync(&index, &["apps/admin/jsconfig.json", "apps/admin/main.js"]);
        assert_eq!(
            result.references_resurrected, 0,
            "a new config is not a pre-resolution language change: {result:?}"
        );
        assert_eq!(result.edges_reattached, 0);
        assert_eq!(edges(&index), before_edges);
        target(
            &index,
            "apps/admin/main.js",
            "admin",
            "apps/web/b/choice.ts",
        );
        assert_eq!(
            snapshot(&index)
                .get("apps/admin/jsconfig.json")
                .expect("new nested jsconfig stamped")
                .len(),
            16
        );
    });
}
