// codechi:test zit
use super::builder_client_test_support::script;
use super::BuilderClient;
use ::builder::QueuePlace;
use ::watch_sync::WatchSyncError;

mod integration {
    use super::*;

    #[test]
    fn queue_place_in_queries_the_named_folder_and_decodes_the_place() {
        let rows = [
            (r#"{"place":"queued","jobsAhead":6}"#, Ok(QueuePlace::Queued { jobs_ahead: 6, cold_builds_ahead: 0 })),
            (
                r#"{"place":"queued","jobsAhead":1,"coldBuildsAhead":2}"#,
                Ok(QueuePlace::Queued { jobs_ahead: 1, cold_builds_ahead: 2 }),
            ),
            (r#"{"place":"running"}"#, Ok(QueuePlace::Running)),
            (r#"{"place":"notQueued"}"#, Ok(QueuePlace::NotQueued)),
            (r#"{"place":"olderFormat"}"#, Ok(QueuePlace::OlderFormat)),
            (
                r#"{"place":"queued"}"#,
                Err(WatchSyncError::Failed("the index builder's queue place reply is not a queue place".into())),
            ),
        ];
        for (result, expected) in rows {
            let body = format!(
                r#"printf '{{"op":"ready","pid":1}}\n'; read -r line
case "$line" in
  *'"op":"queuePlace","id":1,"root":"/x/r","folder":"alt","ask":true'*) printf '{{"id":1,"ok":true,"result":{result}}}\n';;
  *) printf '{{"id":1,"ok":false,"error":"wrong request","errorName":"Error"}}\n';;
esac
read -r line"#
            );
            let client = BuilderClient::start(script(&body).0);
            assert_eq!(client.queue_place_in("/x/r", Some("alt"), true), expected, "{result}");
        }
    }
}
