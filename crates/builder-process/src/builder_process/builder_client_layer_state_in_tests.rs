// codechi:test zit
mod integration {
    use super::super::builder_client_test_support::script;
    use super::super::BuilderClient;
    use ::builder::LayerState;
    use ::watch_sync::WatchSyncError;

    #[test]
    fn layer_state_in_sends_the_folder_and_requires_a_valid_result() {
        for (result, expected) in [
            (r#", "result":{"state":"running"}"#, Some(Some(LayerState::Running))),
            (r#", "result":{"state":"failed","message":"m"}"#, Some(Some(LayerState::Failed { message: "m".into() }))),
            (r#", "result":{"state":"olderFormat"}"#, Some(Some(LayerState::OlderFormat))),
            (r#", "result":{"state":"failed"}"#, None),
            (r#", "result":null"#, Some(None)),
            ("", Some(None)),
        ] {
            let body = format!(
                r#"printf '{{"op":"ready","pid":1}}\n'; read -r line
case "$line" in
  *'"op":"layerState","id":1,"root":"/x/r","folder":"alt"'*) printf '{{"id":1,"ok":true{result}}}\n';;
  *) printf '{{"id":1,"ok":false,"error":"wrong request","errorName":"Error"}}\n';;
esac
read -r line"#
            );
            let client = BuilderClient::start(script(&body).0);
            let answer = client.layer_state_in("/x/r", Some("alt"), false);
            match expected {
                Some(state) => assert_eq!(answer, Ok(state)),
                None => assert!(matches!(answer, Err(WatchSyncError::Failed(m)) if m.contains("/x/r"))),
            }
        }
    }
}
