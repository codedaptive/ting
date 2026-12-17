// codechi:test rit
use super::builder_client_test_support::script;
use super::BuilderClient;
use ::builder::registry::{ProjectKind, RegisteredProject};
use ::watch_sync::WatchSyncError;

/// The failure the stand-in answers to anything but the expected `register` request.
const NOT_REGISTER: &str = "not the register request";

/// A builder answering its first request with `answer` when it is `register` of `/x/r` over `/x/b` as an overlay
/// with id 1, and with a `NOT_REGISTER` failure otherwise.
fn answering(answer: &str) -> BuilderClient {
    let body = format!(
        r#"printf '{{"op":"ready","pid":1}}\n'; read -r line
case "$line" in
  *'"op":"register"'*) case "$line" in
    *'"id":1,'*'"root":"/x/r"'*'"base":"/x/b"'*'"kind":"overlay"'*) printf '%s\n' '{answer}';;
    *) printf '{{"id":1,"ok":false,"error":"{NOT_REGISTER}","errorName":"Error"}}\n';;
  esac;;
  *) printf '{{"id":1,"ok":false,"error":"{NOT_REGISTER}","errorName":"Error"}}\n';;
esac
read -r line"#
    );
    BuilderClient::start(script(&body).0)
}

mod integration {
    use super::*;

    #[test]
    fn the_answer_is_the_record_or_the_builders_failure() {
        let record = RegisteredProject {
            root: "/x/r".into(),
            common_dir: Some("/x/.git".into()),
            flags: 1,
            registered_at: "2026-12-01T00:00:00.000Z".into(),
            seed_nonce: None,
        };
        let no_record = Err(WatchSyncError::Failed("the index builder answered register without a record".into()));
        let rows: [(&str, Result<RegisteredProject, WatchSyncError>); 4] = [
            (
                r#"{"id":1,"ok":true,"result":{"root":"/x/r","commonDir":"/x/.git","flags":1,"registeredAt":"2026-12-01T00:00:00.000Z"}}"#,
                Ok(record),
            ),
            (r#"{"id":1,"ok":true}"#, no_record.clone()),
            (r#"{"id":1,"ok":true,"result":{"filesChanged":4}}"#, no_record),
            (
                r#"{"id":1,"ok":false,"error":"the base /x/b does not exist","errorName":"Error"}"#,
                Err(WatchSyncError::Failed("the base /x/b does not exist".into())),
            ),
        ];
        for (reply, expected) in rows {
            assert_eq!(answering(reply).register("/x/r", "/x/b", ProjectKind::Overlay), expected, "{reply}");
        }
    }
}
