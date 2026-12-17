//! `BuilderClient::catch_up_layer` against a stand-in builder child: each answer the builder can give and what the
//! client makes of it.

use std::time::Duration;

use ::builder_protocol::CatchUpOutcome;
use ::builder_process_client::BuilderClient;
use ::watch_sync_errors::WatchSyncError;

/// The child validates the first request before it returns the supplied answer.
fn answering(answer: &str) -> BuilderClient {
    let mut options = crate::stand_in::options("catch-up", None, Duration::from_secs(10));
    options.envs.push(("CCTING_TEST_REPLY".into(), answer.into()));
    BuilderClient::start(options)
}

pub(crate) fn cases(cases: &mut crate::Cases) {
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
        cases.check(answer, move || {
            assert_eq!(answering(answer).catch_up_layer("/x/r", Duration::from_millis(50)), expected);
        });
    }
}
