// codechi:test rit
use std::sync::mpsc::TryRecvError;
use std::sync::Arc;
use std::time::Duration;

use ::builder_process::BuilderClientOptions;
use ::builder_process::BuilderClientTimings;

use crate::support::temp_tree;
use crate::test_client::TestClient;

#[test]
fn start_retains_the_end_notifier_while_the_client_is_alive() {
    // Residual limit: an unresponsive child/reader beyond the 60 s end ceiling fails teardown and may outlive its
    // tree. This shell uses only builtins and exits on stdin EOF, without a sleep or real timeout wait.
    let tree = temp_tree("cleanup-client-start");
    let options = BuilderClientOptions {
        program: "/bin/sh".into(),
        args: vec![
            "-c".into(),
            "cd \"$CCTING_TEST_ROOT\"; printf '{\"op\":\"ready\",\"pid\":%s}\\n' $$; while IFS= read -r line; do :; done".into(),
        ],
        envs: vec![("CCTING_TEST_ROOT".into(), tree.root.clone().into_os_string())],
        timings: BuilderClientTimings { stop_wait: Duration::from_secs(1), ..BuilderClientTimings::default() },
        log: Arc::new(|_| {}),
    };
    let guard = TestClient::start(options);
    assert!(guard.client.as_ref().unwrap().pid().is_some());
    assert!(matches!(guard.ended.try_recv(), Err(TryRecvError::Empty)));
    drop(guard);
    assert!(tree.root.is_dir(), "the tree remains owned by its own guard");
}
