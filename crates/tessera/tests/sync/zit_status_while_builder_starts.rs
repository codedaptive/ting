// codechi:test zit

use std::time::Instant;

use ::watch_sync::WatchSyncError;

use crate::builder_process_support::{client_options, LIMIT};
use crate::support::temp_tree;
use crate::test_client::TestClient;

#[test]
#[ignore]
fn silent_builder_child() {
    std::io::copy(&mut std::io::stdin(), &mut std::io::sink()).unwrap();
}

#[test]
fn zit_layer_state_answers_within_its_bound_while_the_builder_starts() {
    let tree = temp_tree("status-builder-starting");
    let mut options = client_options(&tree.root.join("state"), LIMIT);
    options.args = ["--exact", "zit_status_while_builder_starts::silent_builder_child", "--ignored", "--nocapture", "-q", "--test-threads=1"]
        .into_iter().map(Into::into).collect();
    let guard = TestClient::start(options);
    let client = guard.client.as_ref().unwrap();
    assert!(client.pid().is_some());
    let started = Instant::now();
    let answer = client.layer_state_in(tree.root.to_str().unwrap(), None);
    let elapsed = started.elapsed();
    assert!(matches!(answer, Err(WatchSyncError::Failed(message)) if message == "the index builder did not answer within 2000 ms"));
    assert!(elapsed < LIMIT / 2, "builder startup wait was not bounded: {elapsed:?}");
}
