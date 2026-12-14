use index_data::{IndexPhase, IndexProgress, IndexResult, IndexTimings, ResolutionOutcome, SyncResult};
use serde_json::{from_value, json, to_value};

fn build_result() -> IndexResult {
    IndexResult {
        success: true,
        cancelled: false,
        files_discovered: 10,
        files_indexed: 4,
        files_unsupported: 3,
        files_skipped: 2,
        files_errored: 1,
        files_skipped_unsupported: Some(6),
        top_unsupported_extensions: None,
        nodes_created: 6,
        edges_created: 7,
        references_stored: 8,
        warnings: vec!["late".into()],
        errors: vec![from_value(json!({"message":"broken","severity":"error"})).unwrap()],
        resolution: ResolutionOutcome::Ran(()),
        timings: IndexTimings {
            scan_ms: 2.0,
            total_ms: 11.5,
            ..Default::default()
        },
    }
}

#[test]
fn progress() {
    use IndexPhase::*;
    for phase in [Scanning, Parsing, Storing, Resolving, Linking] {
        for (current, total, current_file) in [(0, 0, None), (1, 3, Some("a".into()))] {
            let report = IndexProgress {
                phase,
                current,
                total,
                current_file,
            };
            let wire = to_value(&report).unwrap();
            assert_eq!(wire.get("currentFile").is_none(), report.current_file.is_none());
            assert_eq!(from_value::<IndexProgress>(wire).unwrap(), report);
        }
    }
}

#[test]
fn build() {
    let result = build_result();
    assert_eq!(
        to_value(&result).unwrap(),
        json!({
            "success":true, "cancelled":false, "filesDiscovered":10, "filesIndexed":4,
            "filesUnsupported":3, "filesSkipped":2, "filesErrored":1,
            "nodesCreated":6, "edgesCreated":7, "referencesStored":8,
            "errors":[{"message":"broken","severity":"error"}], "resolutionError":null,
            "totalMs":11.5, "warnings":["late"]
        })
    );
}

#[test]
fn sync() {
    let result = SyncResult {
        success: false,
        cancelled: true,
        files_checked: 9,
        added: vec!["b".into(), "a".into()],
        modified: vec!["m".into()],
        removed: vec!["r".into()],
        unchanged: 4,
        failed: vec!["f".into()],
        nodes_removed: 3,
        edges_reattached: 2,
        references_resurrected: 1,
        extraction: build_result(),
        warnings: vec!["pending".into()],
    };
    assert_eq!(
        to_value(&result).unwrap(),
        json!({
            "success":false, "cancelled":true, "filesChecked":9, "added":["b","a"], "modified":["m"],
            "removed":["r"], "unchanged":4, "failed":["f"], "nodesRemoved":3, "edgesReattached":2,
            "referencesResurrected":1, "extraction":&result.extraction, "warnings":["pending"]
        })
    );
}

#[test]
fn resolution_and_timing_on_the_wire() {
    for (outcome, message) in [
        (ResolutionOutcome::Failed { error: "locked".into() }, Some("locked")),
        (ResolutionOutcome::Ran(()), None),
        (
            ResolutionOutcome::NotRun {
                reason: "cancelled".into(),
            },
            None,
        ),
    ] {
        let mut result = build_result();
        result.resolution = outcome;
        let mut wire = to_value(&result).unwrap();
        assert_eq!(wire["resolutionError"], json!(message));
        let read: IndexResult = from_value(wire.clone()).unwrap();
        assert_eq!(
            read.timings,
            IndexTimings {
                total_ms: 11.5,
                ..Default::default()
            }
        );
        assert_eq!(read.files_skipped_unsupported, None);
        assert_eq!(read.top_unsupported_extensions, None);
        let unreported = ResolutionOutcome::NotRun {
            reason: "the builder's answer does not report resolution".into(),
        };
        assert_eq!(
            read.resolution,
            if message.is_some() {
                result.resolution
            } else {
                unreported.clone()
            }
        );
        wire.as_object_mut().unwrap().remove("resolutionError");
        assert_eq!(from_value::<IndexResult>(wire.clone()).unwrap().resolution, unreported);
        wire["resolutionError"] = json!(3);
        assert!(from_value::<IndexResult>(wire).is_err());
    }
}

#[test]
fn structural_facts_version() {
    use index_data::units::{FunctionFacts, FUNCTION_FACTS_VERSION};
    let facts = FunctionFacts {
        version: FUNCTION_FACTS_VERSION,
        body: Some(("hash".into(),25)),
        forwarded: Some(4),
        ..Default::default()
    };
    let mut value = serde_json::to_value(facts).unwrap();
    let stored: FunctionFacts = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(stored.version, FUNCTION_FACTS_VERSION);
    assert_eq!(stored.body, Some(("hash".into(),25)));
    assert_eq!(stored.forwarded, Some(4));
    value.as_object_mut().unwrap().remove("version");
    assert!(serde_json::from_value::<FunctionFacts>(value).is_err());
}
