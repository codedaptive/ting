//! Stop and reap a test client's builder before deleting its files.

use std::sync::mpsc::RecvTimeoutError;

use crate::builder_process_support::{force_kill, LIMIT as END_WAIT};
use crate::test_client::TestClient;

impl Drop for TestClient {
    fn drop(&mut self) {
        let Some(client) = self.client.take() else { return };
        client.stop();
        if let Some(pid) = client.pid() {
            // Production stop can leave an active job running. A test must not leave that child writing into a tree
            // its next local's drop removes. Stopping has disabled restarts; the reader reaps the killed child.
            force_kill(pid);
        }
        drop(client);
        if !matches!(self.ended.recv_timeout(END_WAIT), Err(RecvTimeoutError::Disconnected)) {
            // Residual limit: a stuck child/reader can outlive the tree after the end-event ceiling. Preserve a
            // test's existing panic rather than aborting, but fail any otherwise successful teardown.
            eprintln!("test client teardown timed out: a builder may outlive its scratch tree");
            if !std::thread::panicking() {
                panic!("test client did not end within 60 s");
            }
        }
    }
}
