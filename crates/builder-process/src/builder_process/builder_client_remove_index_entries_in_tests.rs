// codechi:test rit
use super::apply_message::apply_message;
use super::build_ask::BuildAsk;
use super::builder_client_test_support::{script, LIMIT};
use super::when_up::when_up;
use super::BuilderClient;
use ::builder::{IndexRemoval, KeptIndexEntry, KeptIndexReason};
use ::watch_sync::WatchSyncError;

mod integration {
    use super::*;

    #[test]
    fn remove_index_entries_in_parses_reply_and_forgets_root() {
        let invalid = Err(WatchSyncError::Failed("the index builder's removeIndex reply is not an index removal".into()));
        let rows = [
            (r#"{"id":1,"ok":true,"result":{"removed":true,"kept":[{"path":"/x/r/.ccting/notes.txt","reason":"foreign"}]}}"#, Ok(IndexRemoval { removed: true, kept: vec![KeptIndexEntry { path: "/x/r/.ccting/notes.txt".into(), reason: KeptIndexReason::Foreign }], unlinked: vec![] })),
            (r#"{"id":1,"ok":true}"#, invalid.clone()),
            (r#"{"id":1,"ok":true,"result":{"removed":1}}"#, invalid.clone()),
            (r#"{"id":1,"ok":true,"result":{"removed":true}}"#, invalid),
            (r#"{"id":1,"ok":false,"error":"cannot delete","errorName":"Error"}"#, Err(WatchSyncError::Failed("cannot delete".into()))),
            (r#"{"id":1,"ok":false,"error":"locked","errorName":"LockUnavailableError"}"#, Err(WatchSyncError::LockUnavailable("locked".into()))),
        ];
        for (reply, expected) in rows {
            let body = format!(r#"printf '{{"op":"ready","pid":1}}\n'; read -r line
case "$line" in
  *'"op":"removeIndex","id":1,"root":"/x/r"}}'*) printf '%s\n' '{reply}';;
  *) printf '{{"id":1,"ok":false,"error":"wrong request","errorName":"Error"}}\n';;
esac
read -r line"#);
            let client = BuilderClient::start(script(&body).0);
            {
                let (mut state, up) = when_up(&client.shared, client.shared.lock(), LIMIT);
                assert!(up);
                state.held.insert(("/x/r".into(), None), ("/x/r".into(), None));
                state.building.push((("/x/r".into(), None), BuildAsk { project_path: "/x/r".into(), anchor_root: None, folder: None }));
                apply_message(&mut state, serde_json::from_str(r#"{"op":"freshness","state":{"root":"/x/r","watching":true,"degradedReason":null,"recovering":false,"pendingFiles":[]}}"#).unwrap());
            }
            assert_eq!(client.remove_index_entries_in("/x/r", None), expected, "{reply}");
            let state = client.shared.lock();
            assert!(state.held.is_empty() && state.building.is_empty() && state.fresh.is_empty(), "{reply}");
        }
    }
}
