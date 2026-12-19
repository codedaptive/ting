use super::session_start::session_start;
use super::ClientPeers;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc};
use std::thread::{self, ThreadId};
use std::time::Duration;

struct Builder(mpsc::Sender<(PathBuf, Option<String>, ThreadId)>);

impl ProjectBuilder for Builder {
    fn session_start_in(&self, path: &Path, folder: Option<&str>) {
        self.0.send((path.to_owned(), folder.map(str::to_owned), thread::current().id())).unwrap();
    }

    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        panic!("session start must not ensure")
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

#[test]
fn session_start_only_for_non_control_launch_dir() {
    for (control, dir, expected) in [(false, Some("/repo"), true), (true, Some("/repo"), false), (false, None, false)] {
        let peers = ClientPeers {
            pid: 1,
            host_pid: None,
            launch_dir: dir.map(PathBuf::from),
            focus: None,
            session: None,
            tokens_saved: None,
            tools: None,
            control,
        };
        let (tx, rx) = mpsc::channel();
        let builder: Arc<dyn ProjectBuilder> = Arc::new(Builder(tx));
        session_start(Some(&peers), Some(&builder));
        drop(builder);
        if expected {
            let (path, folder, worker) = rx.recv_timeout(Duration::from_secs(5)).unwrap();
            assert_eq!(path, Path::new("/repo"));
            assert_eq!(folder, None);
            assert_ne!(worker, thread::current().id());
        } else {
            assert_eq!(rx.try_recv(), Err(mpsc::TryRecvError::Disconnected), "{peers:?}");
        }
    }
}
