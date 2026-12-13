use std::process::Command;
use std::time::Duration;

use crate::support::temp_tree;
use crate::test_client::TestClient;

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("a_child_past_the_client_stop_wait_is_reaped_before_its_tree_on_success_and_unwind", move || {
        // Residual limit: a stuck child/reader past the 60 s end-event ceiling fails teardown and may outlive its tree.
        // Killing the parked child produces the event directly; the test never waits out a real timeout.
        for panics in [false, true] {
            let (send, take) = std::sync::mpsc::channel();
            let outcome = std::panic::catch_unwind(move || {
                let tree = temp_tree("cleanup-client");
                let options = crate::stand_in::options("park", Some(&tree.root), Duration::ZERO);
                let client = TestClient::start(options);
                // The PID is available as soon as spawn returns. Wait for the peer to own the tree.
                let pid = client.client.as_ref().unwrap().pid().unwrap();
                assert!(crate::builder_process_support::wait_until(|| {
                    std::fs::read_to_string(tree.root.join("parked")).ok().as_deref() == Some(&pid.to_string())
                }));
                send.send((tree.root.clone(), pid)).unwrap();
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
    });
}
