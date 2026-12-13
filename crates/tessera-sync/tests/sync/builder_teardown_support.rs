//! Real repositories, indexes and bounded execution for teardown tests.

use std::fs;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use ::builder_registry::{register_project, RegisterOptions, RegisteredProject};
use ::builder_seed::stamp_seed_nonce;
use ::store_location::database_path;
use ::store_handle::Store;
use crate::support::{git, temp_tree, write, TempTree};

pub fn guarded(body: impl FnOnce() + Send + 'static) {
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = send.send(std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)));
    });
    match receive.recv_timeout(Duration::from_secs(180)).expect("teardown test timed out") {
        Ok(()) => {}
        Err(panic) => std::panic::resume_unwind(panic),
    }
}

pub struct Fixture {
    pub tree: TempTree,
    pub state: PathBuf,
    pub main: PathBuf,
    pub root: PathBuf,
    pub common: PathBuf,
}

impl Fixture {
    pub fn new(name: &str) -> Self {
        let tree = temp_tree(name);
        let state = tree.root.join("state");
        let main = tree.root.join("main");
        let root = tree.root.join("wt");
        fs::create_dir_all(&main).unwrap();
        git(&main, &["init", "-q"]);
        write(&main, "app.rs", "pub fn app() {}\n");
        git(&main, &["add", "."]);
        git(&main, &["commit", "-q", "-m", "initial"]);
        git(&main, &["worktree", "add", "-q", "--detach", "../wt", "HEAD"]);
        let common = fs::canonicalize(main.join(".git")).unwrap();
        Self { tree, state, main, root, common }
    }

    pub fn register(&self, seeded: bool, nonce: Option<String>) -> RegisteredProject {
        register_project(&self.state, &self.root, &RegisterOptions {
            seeded,
            seed_nonce: nonce,
            common_dir: Some(self.common.to_string_lossy().into_owned()),
            ..Default::default()
        }).unwrap()
    }

    pub fn index(&self) -> String {
        let db = database_path(&self.root);
        let store = Store::open_writer(&db).unwrap();
        store.close().unwrap();
        stamp_seed_nonce(&db).unwrap()
    }

    pub fn prune(&self) {
        fs::remove_file(self.root.join(".git")).unwrap();
        git(&self.main, &["worktree", "prune"]);
    }
}
