// codechi:test zit
mod integration {
    use super::super::builder_client_test_support::script;
    use super::super::BuilderClient;
    use ::builder::SessionStartQueued;
    use ::watch_sync::WatchSyncError;

    #[test]
    fn session_start_in_sends_the_project_and_folder_and_requires_a_valid_result() {
        for (result, expected) in [
            (
                r#", "result":{"kind":"copy","root":"/x/r","source":"/x/s"}"#,
                Some(SessionStartQueued::Copy { root: "/x/r".into(), source: "/x/s".into() }),
            ),
            (r#", "result":{"kind":"nothing"}"#, Some(SessionStartQueued::Nothing)),
            ("", None),
        ] {
            let body = format!(
                r#"printf '{{"op":"ready","pid":1}}\n'; read -r line
case "$line" in
  *'"op":"sessionStart","id":1,"projectPath":"/x/r","folder":"alt"'*) printf '{{"id":1,"ok":true{result}}}\n';;
  *) printf '{{"id":1,"ok":false,"error":"wrong request","errorName":"Error"}}\n';;
esac
read -r line"#
            );
            let client = BuilderClient::start(script(&body).0);
            let answer = client.session_start_in("/x/r", Some("alt"));
            match expected {
                Some(queued) => assert_eq!(answer, Ok(queued)),
                None => assert!(matches!(answer, Err(WatchSyncError::Failed(m)) if m.contains("/x/r"))),
            }
        }
    }
}
