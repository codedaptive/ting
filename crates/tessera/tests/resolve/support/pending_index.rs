//! A project indexed into a real store in a temp folder with every reference left pending: the variant of
//! `store_index` that resolves nothing, so a test can run a store driver itself. Files are written under a root, each
//! file's extraction is written as one batch, and the temp folder, the `Store` and the root stay alive.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use ::extract::extract_file;
use ::shared::{FileRecord, UnresolvedReference};
use ::source_files::detect_language;
use ::store::location::DATABASE_FILENAME;
use ::store::{Store, StoreBatch};

/// A temp folder holding `root/` and `index/` with the store's database file (`DATABASE_FILENAME`), removed on drop.
struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn temp_dir() -> TempDir {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("tessera-pending-it-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("root")).expect("create the root");
    TempDir(dir)
}

/// The indexed project. Fields drop in order: the store closes before the temp folder is removed.
pub struct PendingIndex {
    pub store: Store,
    pub root: PathBuf,
    _dir: TempDir,
}

impl PendingIndex {
    /// Writes `files` under a fresh root and stores each file's extraction as one batch, each reference with its
    /// file and language (as `store_index` does, after the fork's builder); nothing is resolved.
    pub fn new(files: &[(&str, &str)]) -> PendingIndex {
        let dir = temp_dir();
        let root = dir.0.join("root");
        let store = Store::open_writer(&dir.0.join("index").join(DATABASE_FILENAME)).expect("open the store");
        for (path, content) in files {
            let full = root.join(path);
            std::fs::create_dir_all(full.parent().expect("a parent")).expect("create folders");
            std::fs::write(&full, content).expect("write the file");
            let language = detect_language(path, Some(content), None, None);
            let mut found =
                extract_file(path, content, language).unwrap_or_else(|e| panic!("extracting {path}: {e:?}"));
            for r in &mut found.unresolved_references {
                r.file_path.get_or_insert_with(|| path.to_string());
                r.language.get_or_insert(language);
            }
            let record = FileRecord {
                path: path.to_string(),
                content_hash: format!("{:x}", content.len()),
                language,
                size: content.len() as u64,
                modified_at: 0,
                indexed_at: 0,
                node_count: found.nodes.len() as u32,
                errors: None,
                test_level: None,
                generated: None,
                reads_env: None,
            };
            store
                .write_batch(&StoreBatch {
                    nodes: &found.nodes,
                    edges: &found.edges,
                    references: &found.unresolved_references,
                    files: &[record],
                })
                .expect("write the file's batch");
        }
        PendingIndex { store, root, _dir: dir }
    }

    /// The pending references of `file`, in row order.
    pub fn pending_in(&self, file: &str) -> Vec<UnresolvedReference> {
        self.store.pending_references_in_files_after(&[file.to_string()], 0, 10_000, None).expect("read pending")
    }

    /// Each pending reference of `file` as `kind name`, in row order.
    pub fn pending_names(&self, file: &str) -> Vec<String> {
        self.pending_in(file).iter().map(|r| format!("{} {}", r.reference_kind.as_str(), r.reference_name)).collect()
    }

    /// Each stored edge out of the nodes named `name`, as `kind name -> target-name in target-file`, sorted.
    pub fn edges_from(&self, name: &str) -> Vec<String> {
        let from = self.store.nodes_by_name(name).expect("read nodes");
        let ids: Vec<&str> = from.iter().map(|n| n.id.as_str()).collect();
        let mut out: Vec<String> = self
            .store
            .edges_out_of(&ids, &[])
            .expect("read edges")
            .iter()
            .map(|e| {
                let target = self.store.node_by_id(&e.target).expect("read a node");
                let target = target.map_or_else(|| e.target.clone(), |n| format!("{} in {}", n.name, n.file_path));
                format!("{} {name} -> {target}", e.kind.as_str())
            })
            .collect();
        out.sort();
        out
    }
}
