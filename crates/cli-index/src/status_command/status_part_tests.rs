// codechi:test zut
use super::status_part::StatusPart;

#[test]
fn status_part_text_name() {
    for (part, text) in [
        (StatusPart::Counts, "counts"), (StatusPart::Files, "file health"),
        (StatusPart::Changes, "changes on disk"), (StatusPart::Store, "index file"),
        (StatusPart::Worktree, "worktree check"), (StatusPart::LayerBuild, "layer build"),
        (StatusPart::IndexSync, "index sync"), (StatusPart::LayerStates, "layer states"),
    ] { assert_eq!(part.text_name(), text, "{text}"); }
}

#[test]
fn status_part_json_keys() {
    for (part, keys) in [
        (StatusPart::Counts, &[
            "fileCount", "nodeCount", "edgeCount", "nodesByKind", "languages", "filesByLanguage",
            "parsedFilesByLanguage", "unparsedLanguages", "pendingRefs",
        ][..]),
        (StatusPart::Files, &["reindexRecommended", "frameworksChangedSinceIndex", "filesNeedingReindex", "filesWithParseErrors"][..]),
        (StatusPart::Changes, &["pendingChanges"][..]),
        (StatusPart::Store, &["lastIndexed", "dbSizeBytes", "walSizeBytes", "backend", "journalMode", "rebuildInProgress"][..]),
        (StatusPart::Worktree, &["worktreeMismatch"][..]),
        (StatusPart::LayerBuild, &["layerBuild"][..]),
        (StatusPart::IndexSync, &["indexSync"][..]),
        (StatusPart::LayerStates, &["indexState"][..]),
    ] { assert_eq!(part.json_keys(), keys, "{keys:?}"); }
}
