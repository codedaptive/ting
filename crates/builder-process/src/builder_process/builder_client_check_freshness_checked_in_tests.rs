// codechi:test zit
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use super::builder_client_test_support::{script, silent, HANG, LIMIT};
use super::when_up::when_up;
use super::{BuilderClient, FreshnessError, OverCeiling};
use ::builder::FreshnessCheck;
use ::watch_sync::WatchSyncError;

#[test]
fn check_freshness_times_out_when_the_builder_is_silent() {
    for (case, timeout, expected) in [
        ("zero", Some(Duration::ZERO), Err(FreshnessError::Failed(WatchSyncError::Failed("the index builder did not answer within 0 ms".into())))),
        ("public", None, Err(FreshnessError::Failed(WatchSyncError::Failed("the index builder did not answer within 2000 ms".into())))),
    ] {
        let client = silent();
        let (state, up) = when_up(&client.shared, client.shared.lock(), LIMIT);
        assert!(up, "{case}");
        drop(state);
        let (send, receive) = mpsc::channel();
        thread::spawn(move || {
            let answer = match timeout {
                Some(timeout) => client.check_freshness_asked("/x/r", None, timeout),
                None => client.check_freshness_checked_in("/x/r", None),
            };
            let _ = send.send(answer);
        });
        let answer = receive.recv_timeout(HANG).unwrap_or_else(|error| panic!("{case}: freshness call did not complete: {error}"));
        assert_eq!(answer, expected, "{case}");
    }
}

#[test]
fn check_freshness_checked_in_sends_the_folder_and_decodes_the_reply() {
    for (reply, expected) in [
        (r#"{"id":1,"ok":true,"result":"syncQueued"}"#, Ok(FreshnessCheck::SyncQueued)),
        (r#"{"id":1,"ok":false,"error":"gone","errorName":"NotHeldError"}"#, Err(FreshnessError::Failed(WatchSyncError::NotHeld("gone".into())))),
        (r#"{"id":1,"ok":false,"error":"too deep","errorName":"LineageCeilingError","result":{"root":"/x/r","levels":9}}"#, Err(FreshnessError::OverCeiling(OverCeiling { root: "/x/r".into(), levels: 9 }))),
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
        assert_eq!(client.check_freshness_checked_in("/x/r", Some("alt")), expected, "{reply}");
    }
}
