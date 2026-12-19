// codechi:test zut
use super::status_part::StatusPart;

#[test]
fn status_part_text_name() {
    for (part, text) in [
        (StatusPart::Counts, "counts"), (StatusPart::Files, "file health"),
        (StatusPart::Changes, "changes on disk"), (StatusPart::LayerBuild, "layer build"),
        (StatusPart::IndexSync, "index sync"),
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
        (StatusPart::LayerBuild, &["layerBuild"][..]),
        (StatusPart::IndexSync, &["indexSync"][..]),
    ] { assert_eq!(part.json_keys(), keys, "{keys:?}"); }
}
