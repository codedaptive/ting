//! Throwaway folders, git repos and a started watcher, and a store snapshot for the sync integration tests.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::sync::Once;
use std::time::Duration;

use ::shared::test_support::TempDir;
use ::shared_model::{EdgeKind, ReferenceKind, UnresolvedReference};
use ::store_handle::Store;
use ::watcher_bursts::ChangeSet;
use ::watcher_runtime::FileWatcher;
use ::watcher_policy::WatchOptions;
use ::watcher_policy::WatchProbe;
static GIT_ENV: Once = Once::new();

/// A temp folder removed on drop.
pub struct TempTree {
    pub root: PathBuf,
    _dir: TempDir,
}

/// A fresh empty folder, canonical (macOS temp folders sit behind a symlink, and the watcher reports real paths).
/// Also points git at the null device once per process: an empty global config without a scratch file to own.
pub fn temp_tree(name: &str) -> TempTree {
    GIT_ENV.call_once(|| {
        std::env::set_var("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" });
        std::env::set_var("GIT_CONFIG_NOSYSTEM", "1");
    });
    let dir = TempDir::new(&format!("sync-{name}"));
    TempTree { root: dir.path.clone(), _dir: dir }
}

/// Writes `body` to `root/rel`, creating its folders.
pub fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

/// Every file record, node, edge and reference (its database row id left out), as sorted lines, and the count of
/// pending references.
pub fn snapshot(store: &Store) -> Vec<String> {
    let kinds: Vec<ReferenceKind> =
        EdgeKind::ALL.iter().map(|kind| ReferenceKind::Edge(*kind)).chain([ReferenceKind::FunctionRef]).collect();
    let mut rows = Vec::new();
    for file in store.all_files().unwrap() {
        rows.push(format!("{file:?}"));
        let nodes = store.nodes_by_file(&file.path).unwrap();
        let ids: Vec<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
        rows.extend(store.edges_out_of(&ids, &[]).unwrap().iter().map(|e| format!("{e:?}")));
        let references = store.references_from_nodes(&ids, &kinds).unwrap();
        rows.extend(references.into_iter().map(|r| format!("{:?}", UnresolvedReference { row_id: None, ..r })));
        rows.extend(nodes.iter().map(|n| format!("{n:?}")));
    }
    rows.push(format!("pending references: {}", store.counts().unwrap().pending_references));
    rows.sort();
    rows
}

/// Runs git in `cwd` with a test identity; panics when it fails. Returns its trimmed stdout.
pub fn git(cwd: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(["-c", "user.email=t@t", "-c", "user.name=t", "-c", "init.defaultBranch=main"])
        .args(args)
        .current_dir(cwd)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?} in {}: {}", cwd.display(), String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A watcher on `root` with `debounce`, the policy fixed to "on" whatever the machine's environment says, and its
/// change sets delivered on the returned channel.
pub fn watch(root: &Path, debounce: Duration) -> (FileWatcher, Receiver<ChangeSet>) {
    let (send, sets) = mpsc::channel();
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    let options = WatchOptions { debounce, probe, ..WatchOptions::default() };
    let watcher = FileWatcher::start(root, options, move |set| {
        let _ = send.send(set);
    })
    .unwrap();
    (watcher, sets)
}

/// Clone the committed tree into an independent repository. A local bundle keeps the transfer
/// inside Git and needs neither a shell for upload-pack nor a network transport.
pub fn clone_head(source: &Path, target: &Path) {
    let bundle = target.with_extension("bundle");
    let path = bundle.to_str().unwrap();
    git(source, &["bundle", "create", path, "--all"]);
    git(source, &["clone", "-q", path, target.to_str().unwrap()]);
    assert_eq!(git(source, &["rev-parse", "HEAD"]), git(target, &["rev-parse", "HEAD"]));
}
