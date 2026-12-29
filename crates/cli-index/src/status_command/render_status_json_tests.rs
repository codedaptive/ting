// codechi:test rit
use super::render_status_json::render_status_json;
use super::render_status_text_tests::{facts, layer};
use repo_state::{PendingChangeCounts, WorktreeIndexMismatch};
use store::IndexCompletion;
use super::status_part::StatusPart;

#[test]
fn zut_status_lineage_json_field() {
    use super::status_lineage_of_tests::moving_pin;
    use ::serde_json::{json, Value};
    use ::server_core::projects::StatusLineageRead;

    for (lineage, late, expected, missing) in [
        (Some(moving_pin()), vec![], Some(json!([{
            "branch": "main", "parent": "base", "scopeDigest": "scope",
            "newest": {"id": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "commit": "aaaaaaa1", "state": "published"},
            "inProgress": {"id": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "commit": "bbbbbbb2", "state": "publishing"},
            "pinned": {"id": "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc", "commit": "ccccccc3", "state": "retiring"}
        }])), None),
        (Some(StatusLineageRead::Read(vec![])), vec![], Some(json!([])), None),
        (Some(StatusLineageRead::NotRead), vec![], Some(Value::Null), None),
        (None, vec![StatusPart::Lineage], None, Some(json!(["lineage"]))),
    ] {
        let mut f = facts();
        f.lineage = lineage;
        f.not_read_in_time = late;
        let report: Value = serde_json::from_str(&render_status_json(&f)).unwrap();
        assert_eq!(report.get("lineage"), expected.as_ref(), "{report}");
        assert_eq!(report.get("notReadInTime"), missing.as_ref(), "{report}");
    }
}

#[test]
fn zut_status_json_gives_the_store_format_and_this_binarys() {
    for (recorded, expected) in [
        (Some(15), serde_json::json!(15)),
        (Some(12), serde_json::json!(12)),
        (None, serde_json::Value::Null),
    ] {
        let mut f = facts();
        f.store_format = recorded;
        let value: serde_json::Value = serde_json::from_str(&render_status_json(&f)).unwrap();
        assert_eq!(value["index"].get("storeFormat"), Some(&expected), "{value}");
        assert_eq!(value["index"]["currentStoreFormat"], 15, "{value}");
    }
}

#[test]
fn render_status_json_unread_parts() {
    for (parts, keys) in [
        (vec![], vec![]),
        (vec![StatusPart::Counts], vec!["fileCount", "nodeCount", "edgeCount", "nodesByKind", "languages", "filesByLanguage", "parsedFilesByLanguage", "unparsedLanguages", "pendingRefs"]),
        (vec![StatusPart::Files], vec!["reindexRecommended", "frameworksChangedSinceIndex", "filesNeedingReindex", "filesWithParseErrors"]),
        (vec![StatusPart::Changes], vec!["pendingChanges"]),
        (vec![StatusPart::LayerBuild, StatusPart::IndexSync], vec!["layerBuild", "indexSync"]),
        (vec![StatusPart::Counts, StatusPart::Changes], vec!["fileCount", "nodeCount", "edgeCount", "nodesByKind", "languages", "filesByLanguage", "parsedFilesByLanguage", "unparsedLanguages", "pendingRefs", "pendingChanges"]),
    ] {
        let mut f = facts();
        f.not_read_in_time = parts;
        let value: serde_json::Value = serde_json::from_str(&render_status_json(&f)).unwrap();
        let root = value.as_object().unwrap();
        let index = value["index"].as_object().unwrap();
        assert!(root.contains_key("projectPath"));
        for key in ["state", "builtWithVersion", "builtWithExtractionVersion"] { assert!(index.contains_key(key), "{key}: {value}"); }
        if keys.is_empty() { assert!(!root.contains_key("notReadInTime"), "{value}"); }
        else { assert_eq!(value["notReadInTime"], serde_json::json!(keys), "{value}"); }
        for key in keys { assert!(!root.contains_key(key) && !index.contains_key(key), "{key}: {value}"); }
    }
}

#[test]
fn zut_populated_index_facts_are_rendered() {
    let mut f = facts();
    f.built_with_version = Some("1.6.2".into());
    f.built_with_extraction_version = Some(27);
    f.reindex_recommended = true;
    f.frameworks_changed = Some(::index::FrameworkChanges { added: vec!["react".into()], removed: vec![] });
    f.index_state = Some(::index::IndexState::Partial);
    f.health = ::shared::IndexHealth {
        needs_reindex: vec!["a.rs".into(), "b.rs".into()],
        parse_errors: vec!["c.rs".into()],
    };
    let value: serde_json::Value = serde_json::from_str(&render_status_json(&f)).unwrap();
    assert_eq!(value["index"], serde_json::json!({
        "builtWithVersion": "1.6.2", "builtWithExtractionVersion": 27,
        "currentExtractionVersion": 28, "storeFormat": 15, "currentStoreFormat": 15, "reindexRecommended": true,
        "frameworksChangedSinceIndex": {"added": ["react"], "removed": []},
        "state": "partial", "pendingRefs": 0,
        "filesNeedingReindex": 2, "filesWithParseErrors": 1
    }));
}

#[test]
fn zut_each_index_state_uses_the_fork_name() {
    for (state, name) in [
        (::index::IndexState::Indexing, "indexing"),
        (::index::IndexState::Complete, "complete"),
        (::index::IndexState::Partial, "partial"),
        (::index::IndexState::Failed, "failed"),
    ] {
        let mut f = facts();
        f.index_state = Some(state);
        let value: serde_json::Value = serde_json::from_str(&render_status_json(&f)).unwrap();
        assert_eq!(value["index"]["state"], name);
    }
}

#[test]
fn zut_absent_index_facts_are_explicit_nulls() {
    let value: serde_json::Value = serde_json::from_str(&render_status_json(&facts())).unwrap();
    let index = value["index"].as_object().unwrap();
    for key in ["builtWithVersion", "builtWithExtractionVersion", "frameworksChangedSinceIndex", "state"] {
        assert_eq!(index.get(key), Some(&serde_json::Value::Null), "{key}");
    }
}

#[test]
fn parsed_languages_are_rendered_in_order_before_pending_changes() {
    for (name, rows, expected) in [
        ("mixed", vec![("go", 2), ("rust", 0)], "\"parsedFilesByLanguage\":{\"go\":2,\"rust\":0},\"unparsedLanguages\":[\"rust\"]"),
        ("empty", vec![], "\"parsedFilesByLanguage\":{},\"unparsedLanguages\":[]"),
        ("all parsed", vec![("go", 1)], "\"parsedFilesByLanguage\":{\"go\":1},\"unparsedLanguages\":[]"),
    ] {
        let mut f = facts();
        f.parsed_by_language = rows.into_iter().map(|(language, count)| (language.into(), count)).collect();
        let output = render_status_json(&f);
        assert!(output.contains(&format!("\"filesByLanguage\":{{\"rust\":2}},{expected},\"pendingChanges\":")), "{name}: {output}");
    }
}

#[test]
fn ordered_json_has_null_mismatch_and_filters_zero_kind_and_language_names() {
    let mut f = facts();
    f.nodes_by_kind = vec![("function".into(), 3), ("zero".into(), 0)];
    f.files_by_language = vec![("rust".into(), 2), ("zero".into(), 0)];
    assert_eq!(render_status_json(&f), concat!(
        "{\"initialized\":true,\"version\":\"1.6.2\",\"projectPath\":\"/repo\",\"indexPath\":\"/repo/.ccting\",",
        "\"lastIndexed\":null,\"fileCount\":2,\"nodeCount\":3,\"edgeCount\":4,",
        "\"dbSizeBytes\":1048576,\"walSizeBytes\":0,",
        "\"backend\":\"PersistenceKit (SQLite) — full WAL + search sidecar\",\"journalMode\":\"wal\",",
        "\"nodesByKind\":{\"function\":3},\"languages\":[\"rust\"],",
        "\"filesByLanguage\":{\"rust\":2,\"zero\":0},",
        "\"parsedFilesByLanguage\":{},\"unparsedLanguages\":[],",
        "\"pendingChanges\":{\"added\":0,\"modified\":0,\"removed\":0},",
        "\"worktreeMismatch\":null,\"rebuildInProgress\":false,",
        "\"index\":{\"builtWithVersion\":null,\"builtWithExtractionVersion\":null,\"currentExtractionVersion\":28,\"storeFormat\":15,\"currentStoreFormat\":15,",
        "\"reindexRecommended\":false,\"frameworksChangedSinceIndex\":null,\"state\":null,",
        "\"pendingRefs\":0,\"filesNeedingReindex\":0,\"filesWithParseErrors\":0},",
        "\"indexState\":[{\"folder\":\"/repo\",\"revision\":\"abc\",\"writes\":4}]}"
    ));
}

#[test]
fn ordered_json_has_mismatch_object_timestamp_and_no_sidecar_label() {
    let mut f = facts();
    f.mismatch = Some(WorktreeIndexMismatch { worktree_root: "/work".into(), index_root: "/repo".into() });
    f.last_indexed_ms = Some(0);
    f.search_sidecar_present = false;
    f.rebuild_in_progress = true;
    f.pending_refs = 7;
    f.changes = PendingChangeCounts { added: 1, modified: 2, removed: 3 };
    f.layer_states = vec![layer("/wt/.ccting/ccting.db", Some(""), 2), layer("/repo/.ccting/ccting.db", None, 7)];
    assert_eq!(render_status_json(&f), concat!(
        "{\"initialized\":true,\"version\":\"1.6.2\",\"projectPath\":\"/repo\",\"indexPath\":\"/repo/.ccting\",",
        "\"lastIndexed\":\"1970-01-01T00:00:00.000Z\",\"fileCount\":2,\"nodeCount\":3,\"edgeCount\":4,",
        "\"dbSizeBytes\":1048576,\"walSizeBytes\":0,",
        "\"backend\":\"PersistenceKit (SQLite) — full WAL, no search sidecar (LIKE and fuzzy search only)\",\"journalMode\":\"wal\",",
        "\"nodesByKind\":{\"function\":3},\"languages\":[\"rust\"],\"filesByLanguage\":{\"rust\":2},",
        "\"parsedFilesByLanguage\":{},\"unparsedLanguages\":[],",
        "\"pendingChanges\":{\"added\":1,\"modified\":2,\"removed\":3},",
        "\"worktreeMismatch\":{\"worktreeRoot\":\"/work\",\"indexRoot\":\"/repo\"},",
        "\"rebuildInProgress\":true,\"index\":{\"builtWithVersion\":null,\"builtWithExtractionVersion\":null,",
        "\"currentExtractionVersion\":28,\"storeFormat\":15,\"currentStoreFormat\":15,\"reindexRecommended\":false,\"frameworksChangedSinceIndex\":null,",
        "\"state\":null,\"pendingRefs\":7,\"filesNeedingReindex\":0,\"filesWithParseErrors\":0},",
        "\"indexState\":[{\"folder\":\"/wt\",\"revision\":null,\"writes\":2},",
        "{\"folder\":\"/repo\",\"revision\":null,\"writes\":7}]}"
    ));
}

#[test]
fn unfinished_layers_add_completeness_before_index_state() {
    let tail = |detail: &str| [
        "\"pendingRefs\":0,\"filesNeedingReindex\":0,\"filesWithParseErrors\":0},",
        "\"completeness\":{\"complete\":false,\"reasons\":[{\"kind\":\"incomplete-index\",",
        "\"detail\":\"", detail, "\"}]},",
        "\"indexState\":[{\"folder\":\"/wt\",\"revision\":\"def\",\"writes\":2},",
        "{\"folder\":\"/repo\",\"revision\":\"abc\",\"writes\":7}]}"
    ].concat();
    use IndexCompletion::{Complete, Incomplete, Unrecorded};
    for (name, top, bottom, waiting, detail) in [
        ("incomplete bottom layer", Complete, Incomplete, 0, "the index's last build or sync did not finish in /repo, and a sync is finishing it"),
        ("incomplete top layer", Incomplete, Complete, 0, "the index's last build or sync did not finish in /wt, and a sync is finishing it"),
        ("unrecorded bottom layer", Complete, Unrecorded, 0, "the index's last build or sync did not finish in /repo, and a sync is finishing it"),
        ("both unfinished", Incomplete, Unrecorded, 0, "the index's last build or sync did not finish in /wt, /repo, and a sync is finishing it"),
        ("two waiting", Incomplete, Complete, 2, "the index's last build or sync did not finish in /wt, and a sync is finishing it: 2 references wait for resolution"),
    ] {
        let mut f = facts();
        f.layer_states = vec![layer("/wt/.ccting/ccting.db", Some("def"), 2), layer("/repo/.ccting/ccting.db", Some("abc"), 7)];
        f.index_state = Some(::index::IndexState::Complete);
        f.layer_states[0].completion = top;
        f.layer_states[1].completion = bottom;
        f.waiting_references = waiting;
        let output = render_status_json(&f);
        let value: serde_json::Value = serde_json::from_str(&output).unwrap();
        if bottom != Complete {
            assert_eq!(value["index"].get("state"), Some(&serde_json::Value::Null), "{name}");
        } else {
            assert_eq!(value["index"]["state"], "complete", "{name}");
        }
        assert!(output.ends_with(&tail(detail)), "{name}: {output}");
    }
}
