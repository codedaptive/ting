use super::status_lineage_of;
use ::server_core::projects::{StatusLineageRead, StatusLineageRow, StatusLineageRowGraph};
use ::store::registry::StoreState;
use ::tool_status::handlers::status::{StatusLineage, StatusLineageGraph, StatusLineageStep};

pub(super) fn moving_pin() -> StatusLineageRead {
    StatusLineageRead::Read(vec![StatusLineageRow {
        branch: Some("main".into()), parent: Some("base".into()), scope_digest: Some("scope".into()),
        newest: Some(StatusLineageRowGraph { identity: Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()), commit: "aaaaaaa1".into(), state: StoreState::Published }),
        in_progress: Some(StatusLineageRowGraph { identity: Some("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into()), commit: "bbbbbbb2".into(), state: StoreState::Publishing }),
        pinned: Some(StatusLineageRowGraph { identity: Some("cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc".into()), commit: "ccccccc3".into(), state: StoreState::Retiring }),
    }])
}

#[test]
fn zut_status_lineage_of() {
    for (read, expected) in [
        (StatusLineageRead::NotRead, StatusLineage::NotRead),
        (StatusLineageRead::Read(vec![]), StatusLineage::Read(vec![])),
        (moving_pin(), StatusLineage::Read(vec![StatusLineageStep {
            branch: "main".into(), parent: Some("base".into()), scope_digest: "scope".into(),
            newest: Some(StatusLineageGraph { id: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(), commit: "aaaaaaa1".into(), state: "published".into() }),
            in_progress: Some(StatusLineageGraph { id: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into(), commit: "bbbbbbb2".into(), state: "publishing".into() }),
            pinned: Some(StatusLineageGraph { id: "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc".into(), commit: "ccccccc3".into(), state: "retiring".into() }),
        }])),
        (StatusLineageRead::Read(vec![StatusLineageRow {
            branch: None, parent: None, scope_digest: None, newest: None,
            in_progress: Some(StatusLineageRowGraph { identity: None, commit: "12345678".into(), state: StoreState::Preparing }), pinned: None,
        }]), StatusLineage::Read(vec![StatusLineageStep {
            branch: "none".into(), parent: None, scope_digest: "none".into(), newest: None,
            in_progress: Some(StatusLineageGraph { id: "none".into(), commit: "12345678".into(), state: "preparing".into() }), pinned: None,
        }])),
    ] {
        assert_eq!(status_lineage_of(&read), expected, "{read:?}");
    }
}
