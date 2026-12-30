//! Close a test service's request pipe and join after its end event, at most the teardown ceiling. Mirrors
//! `TestServiceThread::finish` in crates/ccting/tests/sync/test_service_thread_finish.rs.

use std::sync::mpsc::RecvTimeoutError;

use crate::builder_service_support::END_WAIT;
use crate::test_service_thread::TestServiceThread;

impl TestServiceThread {
    pub(crate) fn finish(&mut self) -> std::thread::Result<()> {
        // A failed request send may poison the wire's mutex; unwinding must still close the pipe.
        self.requests.lock().unwrap_or_else(|error| error.into_inner()).take();
        let Some(thread) = self.thread.take() else { return Ok(()) };
        match self.finished.recv_timeout(END_WAIT) {
            Ok(()) | Err(RecvTimeoutError::Disconnected) => thread.join(),
            Err(RecvTimeoutError::Timeout) => {
                // Residual limit: a stuck serving thread or writer can outlive the tree after this failure.
                let message = "test service did not end within 60 s; a writer may outlive its scratch tree";
                eprintln!("{message}");
                Err(Box::new(message.to_string()))
            }
        }
    }
}
