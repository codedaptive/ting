use std::sync::mpsc::TryRecvError;
use std::time::Duration;

use crate::support::temp_tree;
use crate::test_client::TestClient;

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("start_retains_the_end_notifier_while_the_client_is_alive", move || {
        // Residual limit: an unresponsive child/reader beyond the 60 s end ceiling fails teardown and may outlive its
        // tree. The child exits on stdin EOF without a timeout wait.
        let tree = temp_tree("cleanup-client-start");
        let options = crate::stand_in::options("drain", Some(&tree.root), Duration::from_secs(1));
        let guard = TestClient::start(options);
        assert!(guard.client.as_ref().unwrap().pid().is_some());
        assert!(matches!(guard.ended.try_recv(), Err(TryRecvError::Empty)));
        drop(guard);
        assert!(tree.root.is_dir(), "the tree remains owned by its own guard");
    });
}
