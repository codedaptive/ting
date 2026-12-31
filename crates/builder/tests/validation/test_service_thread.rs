//! A test's service thread, joined before the surrounding scratch tree is removed. Mirrors `TestServiceThread` in

use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// Shares the wire's request sender so dropping this guard can close it, even while the wire is still in scope.
/// Declare after the owning scratch tree, so the thread's final writes finish before that tree is removed.
/// Residual limit: teardown fails after 60 s without end; a stuck thread can then outlive the tree.
pub struct TestServiceThread {
    pub requests: Arc<Mutex<Option<Sender<String>>>>,
    pub thread: Option<JoinHandle<()>>,
    pub finished: Receiver<()>,
}
