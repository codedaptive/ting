// codechi:test zit
use std::time::Instant;

use super::builder_client_test_support::{script, HANG};
use super::BuilderClient;
use ::builder::QueuePlace;
use ::watch_sync::WatchSyncError;

mod integration {
    use super::*;

    #[test]
    fn sync_place_by_queries_the_named_folder_and_decodes_an_optional_place() {
        for (result, expected) in [
            ("null", Ok(None)),
            (r#"{"place":"running"}"#, Ok(Some(QueuePlace::Running))),
            (
                r#"{"place":"queued","jobsAhead":1,"coldBuildsAhead":2}"#,
                Ok(Some(QueuePlace::Queued { jobs_ahead: 1, cold_builds_ahead: 2 })),
            ),
            (
                r#"{"place":"queued"}"#,
                Err(WatchSyncError::Failed("the index builder's sync place reply is not a queue place".into())),
            ),
        ] {
            let body = format!(
                r#"printf '{{"op":"ready","pid":1}}\n'; read -r line
case "$line" in
  '{{"op":"syncPlace","id":1,"root":"/x/r","folder":"alt"}}') printf '{{"id":1,"ok":true,"result":{result}}}\n';;
  *) printf '{{"id":1,"ok":false,"error":"wrong request","errorName":"Error"}}\n';;
esac
read -r line"#
            );
            let client = BuilderClient::start(script(&body).0);
            assert_eq!(client.sync_place_by("/x/r", Some("alt"), Instant::now() + HANG), expected, "{result}");
        }
    }
}
