use super::lineage_json::lineage_json;
use super::status_lineage_of_tests::moving_pin;
use ::serde_json::json;
use ::server_core::projects::{StatusLineageRead, StatusLineageRow, StatusLineageRowGraph};
use ::store::registry::StoreState;

#[test]
fn zut_status_lineage_json() {
    for (read, expected) in [
        (StatusLineageRead::NotRead, json!(null)),
        (StatusLineageRead::Read(vec![]), json!([])),
        (StatusLineageRead::Read(vec![StatusLineageRow {
            branch: Some("base".into()), parent: None, scope_digest: Some("all".into()),
            newest: None, in_progress: None, pinned: None,
        }]), json!([{
            "branch": "base", "parent": null, "scopeDigest": "all",
            "newest": null, "inProgress": null, "pinned": null
        }])),
        (StatusLineageRead::Read(vec![StatusLineageRow {
            branch: None, parent: None, scope_digest: None, newest: None,
            in_progress: Some(StatusLineageRowGraph { identity: None, commit: "12345678".into(), state: StoreState::Preparing }), pinned: None,
        }]), json!([{
            "branch": null, "parent": null, "scopeDigest": null, "newest": null,
            "inProgress": {"id": null, "commit": "12345678", "state": "preparing"}, "pinned": null
        }])),
        (moving_pin(), json!([{
            "branch": "main", "parent": "base", "scopeDigest": "scope",
            "newest": {"id": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "commit": "aaaaaaa1", "state": "published"},
            "inProgress": {"id": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "commit": "bbbbbbb2", "state": "publishing"},
            "pinned": {"id": "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc", "commit": "ccccccc3", "state": "retiring"}
        }])),
    ] {
        assert_eq!(lineage_json(&read), expected, "{read:?}");
    }
}
