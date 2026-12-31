// codechi:test zit
use crate::server::nav::support;

#[test]
fn validation_status_json_reports_the_real_index_facts() {
    let _slot = crate::process_slot::process_slot(false);
    let project = support::Project::indexed("status-json", &[("src/a.ts", "export function hello() { return 1; }\n")]);
    let out = project.run(&["status", "-j"]);
    assert_eq!(out.code, 0, "{out:?}");
    let value: serde_json::Value = serde_json::from_str(&out.out).unwrap();
    let index = value["index"].as_object().unwrap();
    assert_eq!(index.keys().map(String::as_str).collect::<Vec<_>>(), vec![
        "builtWithVersion", "builtWithExtractionVersion", "currentExtractionVersion",
        "storeFormat", "currentStoreFormat", "reindexRecommended", "frameworksChangedSinceIndex", "state", "pendingRefs",
        "filesNeedingReindex", "filesWithParseErrors",
    ]);
    assert_eq!(value["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(value["parsedFilesByLanguage"], serde_json::json!({"typescript": 1}));
    assert_eq!(value["unparsedLanguages"], serde_json::json!([]));
    assert_eq!(index["state"], "complete");
    assert_eq!(index["builtWithVersion"], env!("CARGO_PKG_VERSION"));
    assert_eq!(index["builtWithExtractionVersion"], extract_base::EXTRACTION_VERSION);
    assert_eq!(index["reindexRecommended"], false);
    assert_eq!(index["frameworksChangedSinceIndex"], serde_json::Value::Null);
    assert_eq!(index["filesNeedingReindex"], 0);
    assert_eq!(index["filesWithParseErrors"], 0);
}
