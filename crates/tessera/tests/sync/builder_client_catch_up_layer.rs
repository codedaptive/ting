// codechi:test rit
//! `BuilderClient::catch_up_layer` against a stand-in builder child: each answer the builder can give and what the
//! client makes of it.

use std::time::Duration;

use ::builder::CatchUpOutcome;
use ::builder_process::stand_in_builder::script;
use ::builder_process::BuilderClient;
use ::watch_sync::WatchSyncError;

/// The failure a builder answers any first request other than `catchUpLayer` for `/x/r` within 50 ms with.
const NOT_CATCH_UP: &str = "not a catchUpLayer request for /x/r within 50 ms";

/// A builder answering its first request with `answer` when that request is `catchUpLayer` with `root` `/x/r` and
/// `timeoutMs` 50, and with a `NOT_CATCH_UP` failure otherwise.
fn answering(answer: &str) -> BuilderClient {
    let body = format!(
        r#"printf '{{"op":"ready","pid":1}}\n'; read -r line
case "$line" in
  *'"op":"catchUpLayer"'*'"root":"/x/r"'*'"timeoutMs":50'*) printf '%s\n' '{answer}';;
  *) printf '{{"id":1,"ok":false,"error":"{NOT_CATCH_UP}","errorName":"Error"}}\n';;
esac
read -r line"#
    );
    BuilderClient::start(script(&body).0)
}

#[test]
fn zit_catch_up_layer_answers_the_builders_outcome_or_failure() {
    let not_outcome =
        || Err(WatchSyncError::Failed("the index builder's catch-up reply is not a catch-up outcome".into()));
    let rows: [(&str, Result<CatchUpOutcome, WatchSyncError>); 5] = [
        (r#"{"id":1,"ok":true,"result":{"kind":"caughtUp"}}"#, Ok(CatchUpOutcome::CaughtUp)),
        (r#"{"id":1,"ok":true,"result":{"kind":"timedOut"}}"#, Ok(CatchUpOutcome::TimedOut)),
        (
            r#"{"id":1,"ok":false,"error":"/x/r is not held","errorName":"NotHeldError"}"#,
            Err(WatchSyncError::NotHeld("/x/r is not held".into())),
        ),
        (r#"{"id":1,"ok":true}"#, not_outcome()),
        (r#"{"id":1,"ok":true,"result":{"kind":"seeded","root":"/x/r"}}"#, not_outcome()),
    ];
    for (answer, expected) in rows {
        assert_eq!(answering(answer).catch_up_layer("/x/r", Duration::from_millis(50)), expected, "{answer}");
    }
}
