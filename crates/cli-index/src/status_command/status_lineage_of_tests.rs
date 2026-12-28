use super::status_lineage_of;
use ::server_core::projects::{StatusLineageRead, StatusLineageRow};
use ::store::registry::{LineageGraph, LineageNewest, LineageStep, StoreState};
use ::tool_status::handlers::status::{StatusLineage, StatusLineageGraph, StatusLineageStep};

pub(super) fn moving_pin() -> StatusLineageRead {
    StatusLineageRead::Read(vec![StatusLineageRow {
        step: LineageStep {
            repository: "repo".into(), branch: "main".into(), parent: Some("base".into()), scope_digest: "scope".into(),
        },
        graphs: LineageNewest {
            newest: Some(LineageGraph { graph_id: 8, commit: "aaaaaaa1".into(), state: StoreState::Published }),
            in_progress: Some(LineageGraph { graph_id: 9, commit: "bbbbbbb2".into(), state: StoreState::Publishing }),
            pinned: Some(LineageGraph { graph_id: 6, commit: "ccccccc3".into(), state: StoreState::Retiring }),
        },
    }])
}

#[test]
fn zut_status_lineage_of() {
    for (read, expected) in [
        (StatusLineageRead::NotRead, StatusLineage::NotRead),
        (StatusLineageRead::Read(vec![]), StatusLineage::Read(vec![])),
        (moving_pin(), StatusLineage::Read(vec![StatusLineageStep {
            branch: "main".into(),
            parent: Some("base".into()),
            scope_digest: "scope".into(),
            newest: Some(StatusLineageGraph { id: 8, commit: "aaaaaaa1".into(), state: "published".into() }),
            in_progress: Some(StatusLineageGraph { id: 9, commit: "bbbbbbb2".into(), state: "publishing".into() }),
            pinned: Some(StatusLineageGraph { id: 6, commit: "ccccccc3".into(), state: "retiring".into() }),
        }])),
    ] {
        assert_eq!(status_lineage_of(&read), expected, "{read:?}");
    }
}
