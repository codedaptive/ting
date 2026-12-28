use super::lineage_json::lineage_json;
use super::status_lineage_of_tests::moving_pin;
use ::serde_json::json;
use ::server_core::projects::{StatusLineageRead, StatusLineageRow};
use ::store::registry::{LineageNewest, LineageStep};

#[test]
fn zut_status_lineage_json() {
    let no_graphs = StatusLineageRead::Read(vec![StatusLineageRow {
        step: LineageStep {
            repository: "repo".into(), branch: "base".into(), parent: None, scope_digest: "all".into(),
        },
        graphs: LineageNewest { newest: None, in_progress: None, pinned: None },
    }]);
    for (read, expected) in [
        (StatusLineageRead::NotRead, json!(null)),
        (StatusLineageRead::Read(vec![]), json!([])),
        (no_graphs, json!([{
            "branch": "base", "parent": null, "scopeDigest": "all",
            "newest": null, "inProgress": null, "pinned": null
        }])),
        (moving_pin(), json!([{
            "branch": "main", "parent": "base", "scopeDigest": "scope",
            "newest": {"id": 8, "commit": "aaaaaaa1", "state": "published"},
            "inProgress": {"id": 9, "commit": "bbbbbbb2", "state": "publishing"},
            "pinned": {"id": 6, "commit": "ccccccc3", "state": "retiring"}
        }])),
    ] {
        assert_eq!(lineage_json(&read), expected, "{read:?}");
    }
}
