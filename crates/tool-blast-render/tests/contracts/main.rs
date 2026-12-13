mod json_report;
mod markdown_report;
mod test_support;
mod text_report;

fn check_report_keys(value: &serde_json::Value) {
    let keys = |v: &serde_json::Value| v.as_object().unwrap().keys().cloned().collect::<Vec<_>>();
    assert_eq!(
        keys(&value),
        [
            "basis",
            "depth",
            "changed",
            "unindexed",
            "deleted",
            "seeds",
            "impacted",
            "modules",
            "testModules",
            "areas",
            "strict",
            "outsideFocus"
        ]
    );
    assert_eq!(
        keys(&value["modules"][0]),
        ["label", "labelSource", "key", "files", "symbols", "from"]
    );
    assert_eq!(
        keys(&value["areas"][0]),
        [
            "label",
            "labelSource",
            "key",
            "files",
            "seeds",
            "tests",
            "testFiles",
            "changedTestFiles",
            "reached",
            "behavioural",
            "unreached",
            "seedNames"
        ]
    );
    assert_eq!(value["modules"][0]["labelSource"], "symbol");
    assert_eq!(value["areas"][0]["labelSource"], "symbol");
    assert_eq!(
        keys(&value["changed"][0]),
        ["path", "status", "oldPath", "ranges", "hunks"]
    );
    assert_eq!(
        keys(&value["seeds"][0]),
        ["id", "name", "kind", "path", "span", "wholeFile"]
    );
    assert_eq!(
        keys(&value["impacted"][0]),
        [
            "id",
            "name",
            "kind",
            "path",
            "span",
            "relation",
            "depth",
            "questionable"
        ]
    );
    let ranges = &value["changed"][0]["ranges"];
    assert_eq!(ranges[0]["deletion"], true);
    assert!(ranges[1].get("deletion").is_none());
}
