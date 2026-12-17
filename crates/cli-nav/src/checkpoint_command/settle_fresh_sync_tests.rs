// codechi:test rit
use super::settle_fresh_sync::settle_fresh_sync;
use server_core::protocol::FreshSyncError;
use std::sync::mpsc;

#[test]
fn zut_settle_fresh_sync_writes_one_line_only_for_a_sync_still_running_at_the_cap() {
    let still_running = "The sync started by --fresh is still running after CCTING_FRESH_SETTLE_TIMEOUT_MS (1 ms); \
                         exiting; the sync keeps running in the Ting server's index builder.\n";
    let rows: [(&str, Option<Result<usize, FreshSyncError>>, bool, &str); 4] = [
        ("a sync that ended", Some(Ok(3)), true, ""),
        ("a sync that failed", Some(Err(FreshSyncError::Failed("boom".into()))), true, ""),
        ("a sync thread gone", None, false, ""),
        ("a sync still running", None, true, still_running),
    ];
    for (case, outcome, sender_alive, expected) in rows {
        let (sender, settled) = mpsc::channel();
        if let Some(outcome) = outcome {
            sender.send(outcome).unwrap();
        }
        let kept = sender_alive.then_some(sender);
        let mut err = Vec::new();
        settle_fresh_sync(settled, 1, &mut err);
        drop(kept);
        assert_eq!(String::from_utf8(err).unwrap(), expected, "{case}");
    }
}
