use builder_protocol::{BuildAnswer, BuildProgress, SyncAnswer};
use index::{new_index_result, IndexPhase, IndexProgress, SyncResult};
use serde_json::{from_value, json, to_value};

#[test]
fn progress() {
    use IndexPhase::*;
    for phase in [Scanning, Parsing, Storing, Resolving, Linking] {
        for (current, total, current_file) in [(0, 0, None), (1, 3, Some("a".into()))] {
            let report = IndexProgress { phase, current, total, current_file };
            let wire = to_value(BuildProgress::from(&report)).unwrap();
            assert_eq!(wire.get("currentFile").is_none(), report.current_file.is_none());
            assert_eq!(IndexProgress::from(from_value::<BuildProgress>(wire).unwrap()), report);
        }
    }
}

#[test]
fn build() {
    let mut result = new_index_result(10, 2.0);
    result.success = true;
    result.files_indexed = 4;
    result.files_unsupported = 3;
    result.files_skipped = 2;
    result.files_errored = 1;
    result.nodes_created = 6;
    result.edges_created = 7;
    result.references_stored = 8;
    result.timings.total_ms = 11.5;
    result.errors.push(from_value(json!({"message":"broken","severity":"error"})).unwrap());
    result.warnings.push("late".into());
    assert_eq!(to_value(BuildAnswer::from(&result)).unwrap(), json!({
        "success":true, "cancelled":false, "filesDiscovered":10, "filesIndexed":4,
        "filesUnsupported":3, "filesSkipped":2, "filesErrored":1,
        "nodesCreated":6, "edgesCreated":7, "referencesStored":8,
        "errors":[{"message":"broken","severity":"error"}], "resolutionError":null,
        "totalMs":11.5, "warnings":["late"]
    }));
}

#[test]
fn sync() {
    let result = SyncResult {
        success: false, cancelled: true, files_checked: 9,
        added: vec!["b".into(), "a".into()], modified: vec!["m".into()], removed: vec!["r".into()],
        unchanged: 4, failed: vec!["f".into()], nodes_removed: 3, edges_reattached: 2,
        references_resurrected: 1, extraction: new_index_result(3, 1.0), warnings: vec!["pending".into()],
    };
    assert_eq!(to_value(SyncAnswer::from(&result)).unwrap(), json!({
        "success":false, "cancelled":true, "filesChecked":9, "added":["b","a"], "modified":["m"],
        "removed":["r"], "unchanged":4, "failed":["f"], "nodesRemoved":3, "edgesReattached":2,
        "referencesResurrected":1, "extraction":BuildAnswer::from(&result.extraction), "warnings":["pending"]
    }));
}
