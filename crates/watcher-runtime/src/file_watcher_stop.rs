//! `FileWatcher::stop`: end the watch.

use watcher_worker::WorkerMessage;
use super::FileWatcher;

impl FileWatcher {
    /// Closes every stream and ends the watcher's thread, waiting for it; a burst still pending is dropped. Idempotent.
    /// Called from the watcher's own thread (inside `on_change`) it only asks the thread to end, since waiting there
    /// would wait on itself.
    pub fn stop(&mut self) {
        let _ = self.messages.send(WorkerMessage::Stop);
        if let Some(worker) = self.worker.take() {
            if worker.thread().id() != std::thread::current().id() {
                let _ = worker.join();
            }
        }
    }
}
