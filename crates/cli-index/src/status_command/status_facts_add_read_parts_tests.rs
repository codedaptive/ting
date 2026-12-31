use super::status_facts::StatusFacts;
use super::status_part::StatusPart::{Changes, Index, Lineage};
use ::serde_json::json;
use ::server_core::projects::StatusLineageRead::{NotRead, Read};

#[test]
fn add_read_parts() {
    for (lineage, not_read_in_time, expected) in [
        (Some(NotRead), vec![], json!({
            "lineage": null, "pendingChanges": 2,
            "index": {"builtWithVersion": null, "builtWithExtractionVersion": null, "state": null, "storeFormat": 15}
        })),
        (Some(Read(vec![])), vec![Changes, Index], json!({
            "lineage": [], "index": {"storeFormat": 15},
            "notReadInTime": ["pendingChanges", "builtWithVersion", "builtWithExtractionVersion", "state"]
        })),
        (None, vec![Lineage, Index], json!({
            "pendingChanges": 2, "index": {"storeFormat": 15},
            "notReadInTime": ["lineage", "builtWithVersion", "builtWithExtractionVersion", "state"]
        })),
    ] {
        let mut report = json!({
            "pendingChanges": 2,
            "index": {"builtWithVersion": null, "builtWithExtractionVersion": null, "state": null, "storeFormat": 15}
        });
        let facts = StatusFacts { lineage, not_read_in_time, ..Default::default() };
        facts.add_read_parts(&mut report);
        assert_eq!(report, expected, "{:?}", facts.not_read_in_time);
    }
}
