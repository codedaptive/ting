// codechi:test zut
use super::apply_message::apply_message;
use super::client_state::ClientState;
use super::OverCeiling;
use ::builder::{BuilderReply, BuilderToServer};
use ::watch_sync::WatchSyncError;
use std::time::Duration;

#[test]
fn only_lineage_ceiling_errors_keep_the_root_and_levels_for_the_waiting_request() {
    let mut state = ClientState::new(Duration::ZERO);
    for (id, name) in [(1, "LineageCeilingError"), (2, "Error")] {
        state.pending.insert(id, None);
        let reply = BuilderReply {
            id,
            ok: false,
            result: Some(serde_json::json!({ "root": "/work/topic", "levels": 17 })),
            error: Some("refused".into()),
            error_name: Some(name.into()),
        };
        apply_message(&mut state, BuilderToServer::Reply(reply));
        assert_eq!(state.pending[&id], Some(Err(WatchSyncError::Failed("refused".into()))), "{name}");
    }
    assert_eq!(state.ceilings.remove(&1), Some(OverCeiling { root: "/work/topic".into(), levels: 17 }));
    assert!(!state.ceilings.contains_key(&2));
}
