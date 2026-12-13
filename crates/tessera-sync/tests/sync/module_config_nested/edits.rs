use super::*;

pub(super) fn sync(index: &Indexed, paths: &[&str]) -> SyncResult {
    let changes = ChangeSet {
        changed: paths.iter().map(|s| (*s).into()).collect(),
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
        None,
    )
    .unwrap();
    assert!(
        result.success && !result.cancelled && result.failed.is_empty(),
        "{result:?}"
    );
    assert_eq!(index.store.counts().unwrap().pending_references, 0);
    result
}

pub(super) fn not_reopened(result: &SyncResult) {
    assert_eq!(
        result.extraction.resolution,
        ResolutionOutcome::NotRun {
            reason: NOTHING.into()
        }
    );
    assert_eq!(result.references_resurrected, 0);
    assert_eq!(result.edges_reattached, 0);
    assert_eq!(result.extraction.files_indexed, 0);
}

pub(super) fn add_nested(index: &Indexed) {
    assert!(
        !snapshot(index).contains_key(CONFIG),
        "cold build did not already stamp this key"
    );
    index.write(CONFIG, NESTED);
    index.write(BASE, A);
}

pub(super) fn resolved_after_cold(label: &str) -> Indexed {
    let index = indexed(label, false);
    add_nested(&index);
    index.write(
        "apps/web/main.ts",
        &format!("{WEB}// force importer resolution after adding the config\n"),
    );
    let result = sync(&index, &[CONFIG, BASE, "apps/web/main.ts"]);
    assert_eq!(result.modified, ["apps/web/main.ts"]);
    assert!(
        matches!(result.extraction.resolution, ResolutionOutcome::Ran(ref run) if run.stats.resolved > 0),
        "{result:?}"
    );
    target(&index, "apps/web/main.ts", "web", "apps/web/a/choice.ts");
    let entries = snapshot(&index);
    for key in [CONFIG, BASE] {
        assert_ne!(entries.get(key).map(String::as_str), Some("absent"));
        assert_eq!(entries.get(key).expect("post-sync nested key").len(), 16);
    }
    index
}
