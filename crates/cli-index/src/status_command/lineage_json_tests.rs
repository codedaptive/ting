use super::lineage_json::lineage_json;
use ::serde_json::json;
use ::tool_status::handlers::status::{StatusLineage, StatusLineageGraph, StatusLineageStep};

#[test]
fn zut_status_lineage_json() {
    for (read, expected) in [
        (StatusLineage::NotRead, json!(null)),
        (StatusLineage::Read(vec![]), json!([])),
        (StatusLineage::Read(vec![StatusLineageStep {
            branch: "base".into(),
            parent: None,
            scope_digest: "all".into(),
            newest: None,
            in_progress: None,
            pinned: None,
        }]), json!([{
            "branch": "base", "parent": null, "scopeDigest": "all",
            "newest": null, "inProgress": null, "pinned": null
        }])),
        (StatusLineage::Read(vec![StatusLineageStep {
            branch: "main".into(),
            parent: Some("base".into()),
            scope_digest: "scope".into(),
            newest: Some(StatusLineageGraph { id: 8, commit: "aaaaaaa1".into(), state: "published".into() }),
            in_progress: Some(StatusLineageGraph { id: 9, commit: "bbbbbbb2".into(), state: "publishing".into() }),
            pinned: Some(StatusLineageGraph { id: 6, commit: "ccccccc3".into(), state: "retiring".into() }),
        }]), json!([{
            "branch": "main", "parent": "base", "scopeDigest": "scope",
            "newest": {"id": 8, "commit": "aaaaaaa1", "state": "published"},
            "inProgress": {"id": 9, "commit": "bbbbbbb2", "state": "publishing"},
            "pinned": {"id": 6, "commit": "ccccccc3", "state": "retiring"}
        }])),
    ] {
        assert_eq!(lineage_json(&read), expected, "{read:?}");
    }
}
