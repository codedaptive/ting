// codechi:test zut
use super::status_part::StatusPart;

#[test]
fn status_part_text_name() {
    for (part, text) in [
        (StatusPart::Index, "index format and state"),
        (StatusPart::Counts, "counts"),
        (StatusPart::Files, "file health"),
        (StatusPart::Changes, "changes on disk"),
        (StatusPart::Store, "index file"),
        (StatusPart::Worktree, "worktree check"),
        (StatusPart::Lineage, "lineage"),
        (StatusPart::LayerBuild, "layer build"),
        (StatusPart::IndexSync, "index sync"),
        (StatusPart::IndexState, "index state"),
    ] {
        assert_eq!(part.text_name(), text, "{text}");
    }
}

#[test]
fn status_part_json_keys() {
    for (part, keys) in [
        (StatusPart::Index, &["builtWithVersion", "builtWithExtractionVersion", "state"][..]),
        (StatusPart::Counts, &[
            "fileCount", "nodeCount", "edgeCount", "nodesByKind", "languages", "filesByLanguage",
            "parsedFilesByLanguage", "unparsedLanguages", "pendingRefs",
        ][..]),
        (StatusPart::Files, &["reindexRecommended", "frameworksChangedSinceIndex", "filesNeedingReindex", "filesWithParseErrors"][..]),
        (StatusPart::Changes, &["pendingChanges"][..]),
        (StatusPart::Store, &["lastIndexed", "dbSizeBytes", "walSizeBytes", "backend", "journalMode", "rebuildInProgress"][..]),
        (StatusPart::Worktree, &["worktreeMismatch"][..]),
        (StatusPart::Lineage, &["lineage"][..]),
        (StatusPart::LayerBuild, &["layerBuild"][..]),
        (StatusPart::IndexSync, &["indexSync"][..]),
        (StatusPart::IndexState, &["indexState"][..]),
    ] { assert_eq!(part.json_keys(), keys, "{keys:?}"); }
}
