// codechi:test rit
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use ::builder_process::BuilderClientOptions;
use ::builder_process::BuilderClientTimings;

use crate::support::temp_tree;
use crate::test_client::TestClient;

#[test]
fn a_child_past_the_client_stop_wait_is_reaped_before_its_tree_on_success_and_unwind() {
    // Residual limit: a stuck child/reader past the 60 s end-event ceiling fails teardown and may outlive its tree.
    // Killing this single exec'd child produces the event directly; the test never waits out a real timeout.
    for panics in [false, true] {
        let (send, take) = std::sync::mpsc::channel();
        let outcome = std::panic::catch_unwind(move || {
            let tree = temp_tree("cleanup-client");
            let options = BuilderClientOptions {
                program: "/bin/sh".into(),
                // exec leaves one child, not a shell with a separate sleep that could survive killing the shell.
                args: vec!["-c".into(), "cd \"$CCTING_TEST_ROOT\"; printf '{\"op\":\"ready\",\"pid\":%s}\\n' $$; exec sleep 60".into()],
                envs: vec![("CCTING_TEST_ROOT".into(), tree.root.clone().into_os_string())],
                timings: BuilderClientTimings { stop_wait: Duration::ZERO, ..BuilderClientTimings::default() },
                log: Arc::new(|_| {}),
            };
            let client = TestClient::start(options);
            send.send((tree.root.clone(), client.client.as_ref().unwrap().pid().unwrap())).unwrap();
            if panics {
                panic!("exercise client cleanup");
            }
        });
        assert_eq!(outcome.is_err(), panics);
        let (path, pid) = take.recv().unwrap();
        assert!(!path.exists());
        let alive = Command::new("kill").args(["-0", &pid.to_string()]).output().unwrap();
        assert!(!alive.status.success(), "builder {pid} was not reaped");
    }
}
