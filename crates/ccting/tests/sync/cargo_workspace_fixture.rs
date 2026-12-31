// codechi:test zit
use std::path::PathBuf;

use ::index::{index_repo, IndexOptions, NoSearchSink};
use ::repo_state::GitVcs;
use ::shared::EdgeKind;
use ::store::Store;

use super::support::{git, temp_tree, write, TempTree};

pub struct Workspace {
    pub tree: TempTree,
    pub store: Store,
}

impl Workspace {
    pub fn new(name: &str) -> Self {
        let tree = temp_tree(name);
        let root = tree.root.join("repo");
        write(&root, "Cargo.toml", ROOT);
        for (path, text) in [
            (
                "alpha/Cargo.toml",
                "[package]\nname = \"alpha\"\nversion = \"0.1.0\"\n",
            ),
            (
                "beta/Cargo.toml",
                "[package]\nname = \"beta\"\nversion = \"0.1.0\"\n",
            ),
            ("app/Cargo.toml", APP),
            (
                "inherited/Cargo.toml",
                "[package]\nname = \"inherited\"\nversion = \"0.1.0\"\n[dependencies]\nalpha = { workspace = true }\n",
            ),
            (
                "other/Cargo.toml",
                "[package]\nname = \"other\"\nversion = \"0.1.0\"\n[dependencies]\nbeta = { path = \"../beta\" }\n",
            ),
            ("alpha/src/lib.rs", "pub fn helper() {}\n"),
            (
                "beta/src/lib.rs",
                "pub fn helper() {}\npub fn independent() {}\n",
            ),
            (
                "app/src/lib.rs",
                "pub fn local() {}\npub fn run() { local(); alpha::helper(); }\n",
            ),
            ("inherited/src/lib.rs", "pub fn run() { alpha::helper(); }\n"),
            ("other/src/lib.rs", "pub fn run() { beta::independent(); }\n"),
        ] {
            write(&root, path, text);
        }
        git(&root, &["init", "-q"]);
        git(&root, &["add", "."]);
        git(&root, &["commit", "-q", "-m", "base"]);
        let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
        let vcs = GitVcs::default();
        let options = IndexOptions {
            git: Some(&vcs),
            ..IndexOptions::default()
        };
        assert!(index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None)
            .unwrap()
            .success);
        Self { tree, store }
    }

    pub fn root(&self) -> PathBuf {
        self.tree.root.join("repo")
    }
}

pub const ROOT: &str = "[workspace]\nmembers = [\"alpha\", \"beta\", \"app\", \"inherited\", \"other\"]\n[workspace.dependencies]\nalpha = { path = \"alpha\" }\n";
pub const APP: &str = "[package]\nname = \"app\"\nversion = \"0.1.0\"\n[dependencies]\nalpha = { path = \"../alpha\" }\n";

pub fn targets(store: &Store, file: &str, name: &str) -> Vec<(String, String)> {
    let callers = store.nodes_by_file(file).unwrap();
    let ids: Vec<_> = callers
        .iter()
        .filter(|node| node.name == "run")
        .map(|node| node.id.as_str())
        .collect();
    store
        .edges_out_of(&ids, &[EdgeKind::Calls])
        .unwrap()
        .into_iter()
        .filter_map(|edge| store.node_by_id(&edge.target).unwrap())
        .filter(|node| node.name == name)
        .map(|node| (node.file_path, node.qualified_name))
        .collect()
}

pub fn pending(store: &Store, file: &str, name: &str) -> bool {
    store
        .pending_references_in_files_after(&[file.into()], 0, 1000, None)
        .unwrap()
        .iter()
        .any(|reference| {
            reference.reference_name == name
                || reference.reference_name.ends_with(&format!("::{name}"))
        })
}
