use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_rebuild_retains_a_deleted_nested_config_key_as_absent", move || {
        let index = indexed("nested-deleted-rebuild-14292", true);
        assert_eq!(
            snapshot(&index)
                .get(CONFIG)
                .expect("present before deletion")
                .len(),
            16
        );
        std::fs::remove_file(index.root.join(CONFIG)).unwrap();
        let result = index_repo(
            &index.root,
            &index.store,
            &options(),
            &mut NoSearchSink,
            &mut |_| {},
            None,
        )
        .unwrap();
        assert!(result.success && !result.cancelled, "{result:?}");
        assert_eq!(result.files_errored, 0);
        assert_eq!(
            snapshot(&index).get(CONFIG).map(String::as_str),
            Some("absent")
        );
        // index_repo builds over the existing Store without deleting its old graph rows (its public contract).
        // The old A edge therefore remains; this build must also persist the newly resolved root-fallback edge.
        let calls = index.outgoing("apps/web/main.ts", "web", EdgeKind::Calls);
        let mut targets: Vec<_> = calls
            .iter()
            .map(|(_, node)| (node.file_path.as_str(), node.qualified_name.as_str()))
            .collect();
        targets.sort();
        assert_eq!(
            targets,
            [
                ("apps/web/a/choice.ts", "choose"),
                ("fallback/choice.ts", "choose")
            ]
        );
        let (edge, _) = calls
            .iter()
            .find(|(_, node)| node.file_path == "fallback/choice.ts")
            .expect("the rebuild resolved the new root alias");
        let meta = edge.metadata.as_ref().expect("persisted rebuild answer");
        assert_eq!(
            meta.get("resolvedBy").and_then(|v| v.as_str()),
            Some("import")
        );
        assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.9));
        assert_eq!(meta.get("refName").and_then(|v| v.as_str()), Some("choose"));
        assert_eq!(index.store.counts().unwrap().pending_references, 0);
    });
}
