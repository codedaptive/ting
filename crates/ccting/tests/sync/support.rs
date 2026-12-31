#[path = "support/layer_script.rs"]
pub mod layer_script;

use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::sync::Once;
use std::time::Duration;

use ::index::overlay::catch_up_overlay;
use ::index::{index_repo, IndexOptions, NoSearchSink};
use ::repo_state::GitVcs;
use ::shared::test_support::TempDir;
use ::shared::{EdgeKind, ReferenceKind, UnresolvedReference};
use ::store::Store;
use ::watcher::ChangeSet;
use ::watcher::FileWatcher;
use ::watcher::WatchOptions;
use ::watcher::WatchProbe;
static GIT_ENV: Once = Once::new();

pub fn options(vcs: &GitVcs) -> IndexOptions<'_> {
    IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1, resolve: false, git: Some(vcs), ..IndexOptions::default() }
}

pub struct Fixture {
    pub tree: TempTree,
    pub folder: PathBuf,
    pub base: Store,
}

impl Fixture {
    pub fn new(name: &str, vcs: &GitVcs) -> Self {
        let tree = temp_tree(name);
        let root = tree.root.join("base");
        write(&root, "inside/a.rs", "pub fn inside() {}\n");
        write(&root, "outside/b.rs", "pub fn outside() {}\n");
        write(&root, "outside/notes.xyz", "notes\n");
        write(&root, "outside/tool.abap", "REPORT tool.\n");
        write(&root, ".gitignore", "build/\n");
        write(&root, "build/generated.rs", "pub fn ignored() {}\n");
        git(&root, &["init", "-q"]);
        git(&root, &["add", "."]);
        git(&root, &["commit", "-q", "-m", "base"]);
        let base = Store::open_writer(&tree.root.join("base.db")).unwrap();
        assert!(index_repo(&root, &base, &options(vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        let folder = tree.root.join("folder");
        git(&tree.root, &["clone", "-q", root.to_str().unwrap(), folder.to_str().unwrap()]);
        Self { tree, folder, base }
    }

    pub fn catch_up(&self, vcs: &GitVcs) -> Store {
        let (layer, result) = catch_up_overlay(&self.tree.root.join("layer.db"),
            &|| Ok(Box::new(Store::open_reader(self.base.path()).unwrap())), vcs, &self.folder,
            &options(vcs), &mut |_| {}, None).unwrap();
        assert!(result.is_some_and(|r| r.success));
        layer
    }
}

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

pub fn index_folder_content(dir: &Path) -> BTreeMap<OsString, Vec<u8>> {
    let mut content = BTreeMap::new();
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        if name.as_encoded_bytes().ends_with(b"-shm") {
            continue;
        }
        let wal = name.as_encoded_bytes().ends_with(b"-wal");
        let bytes = match fs::read(entry.path()) {
            Err(error) if wal && error.kind() == std::io::ErrorKind::NotFound => continue,
            read => read.unwrap(),
        };
        if bytes.is_empty() && wal {
            continue;
        }
        content.insert(name, bytes);
    }
    content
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
