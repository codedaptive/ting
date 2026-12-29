// codechi:test zit
use super::builder_client_test_support::script;
use super::BuilderClient;
use ::watch_sync::WatchSyncError;

#[test]
fn check_freshness_in_sends_the_folder_and_decodes_the_reply() {
    for (reply, expected) in [
        (r#"{"id":1,"ok":false,"error":"gone","errorName":"NotHeldError"}"#, Err(WatchSyncError::NotHeld("gone".into()))),
        (r#"{"id":1,"ok":false,"error":"too deep","errorName":"LineageCeilingError","result":{"root":"/x/r","levels":9}}"#, Err(WatchSyncError::Failed("/x/r has 9 lineage levels".into()))),
    ] {
        let body = format!(
            r#"printf '{{"op":"ready","pid":1}}\n'; read -r line
case "$line" in
  *'"op":"checkFreshness","id":1,"root":"/x/r","folder":"alt"'*) printf '%s\n' '{reply}';;
  *) printf '{{"id":1,"ok":false,"error":"wrong request","errorName":"Error"}}\n';;
esac
read -r line"#
        );
        let client = BuilderClient::start(script(&body).0);
        assert_eq!(client.check_freshness_in("/x/r", Some("alt")), expected, "{reply}");
    }
}
