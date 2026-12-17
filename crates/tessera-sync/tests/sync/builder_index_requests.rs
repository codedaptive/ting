//! Index requests through a client talking to a real builder child.

use std::path::Path;
use std::process::{Child, Command};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use ::builder_protocol::{EnsureOutcome, InitAnswer};
use ::builder_process_client::BuilderClient;
use graph_data::DEFAULT_INDEX_DIR;
use ::store_location::{GITIGNORE_CONTENT};
use ::store_location::database_path;
use ::store_handle::Store;
use ::watch_sync_errors::WatchSyncError;

use crate::builder_process_support::{client_options, index, writer_pid, BUILDER_NO_WATCH, LIMIT};
use crate::support::{temp_tree, write};
use crate::test_client::TestClient;

fn client(state: &Path) -> TestClient {
    let mut options = client_options(state, LIMIT);
    options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    TestClient::start(options)
}

fn hold(client: &BuilderClient, root: &str) {
    assert_eq!(client.ensure(root, None), EnsureOutcome::Ready { root: root.to_string() });
    client.caught_up(root);
}

fn has_file(repo: &Path, path: &str) -> bool {
    Store::open_reader(&database_path(repo)).unwrap().file_by_path(path).unwrap().is_some()
}

const ALT: Option<&str> = Some("cg-alt");

struct ForeignProcess(Child);

impl ForeignProcess {
    fn start() -> Self {
        Self(Command::new("sleep").arg("600").spawn().unwrap())
    }

    fn lock(&self, folder: &Path, name: &str) {
        std::fs::write(folder.join(name), format!(r#"{{"pid":{},"mode":"rebuild"}}"#, self.0.id())).unwrap();
    }
}

impl Drop for ForeignProcess {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn build(client: &BuilderClient, root: &str, init: bool, quiet: bool) -> index_data::IndexResult {
    if init {
        let InitAnswer::Built { build, .. } = client.init_in(root, ALT).unwrap() else {
            panic!("expected a new build")
        };
        build
    } else {
        client.index_in(root, ALT, quiet).unwrap()
    }
}

mod locks;
use locks::*;

mod contention;
use contention::*;

#[cfg(unix)]
mod logs;
#[cfg(unix)]
use logs::*;

mod initialization;
mod maintenance;
mod removal;

pub(crate) fn cases(cases: &mut crate::Cases) {
    initialization::cases(cases);
    maintenance::cases(cases);
    removal::cases(cases);
}
