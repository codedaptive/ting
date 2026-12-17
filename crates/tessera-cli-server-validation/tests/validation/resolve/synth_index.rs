//! Resolve and synthesize the census file without framework or import overrides.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use ::source_model::detect_language;
use ::extract_language::extract_language_source;
use ::resolve_base_store::StoreContext;
use ::resolve_store_driver::resolve_store_references;
use ::shared_model::{Edge, FileRecord, NodeKind};
use ::store_location::DATABASE_FILENAME;
use ::store_handle::Store;
use ::graph_data::StoreBatch;

use resolve_synthesis::synthesize_store;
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
    let dir = std::env::temp_dir().join(format!("tessera-synth-it-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("root")).expect("create the root");
    TempDir(dir)
}

fn record(path: &str, content: &str, extraction: &::shared_model::ExtractionResult) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: format!("{:x}", content.len()),
        language: detect_language(path, Some(content), None),
        size: content.len() as u64,
        modified_at: 0,
        indexed_at: 0,
        node_count: extraction.nodes.len() as u32,
        errors: None,
        generated: None,
    }
}

/// An indexed, resolved project. Fields drop in order: the store closes before the temp folder is removed.
pub struct SynthIndex {
    store: Store,
    root: PathBuf,
    _dir: TempDir,
}

impl SynthIndex {
    pub fn new(files: &[(&str, &str)]) -> Self {
        let dir = temp_dir();
        let root = dir.0.join("root");
        let store =
            Store::open_writer(&dir.0.join("index").join(DATABASE_FILENAME)).expect("open the store");
        for (path, content) in files {
            let full = root.join(path);
            std::fs::create_dir_all(full.parent().expect("a parent")).expect("create folders");
            std::fs::write(&full, content).expect("write the file");
            let language = detect_language(path, Some(content), None);
            let mut found = extract_language_source(path, content, language)
                .unwrap_or_else(|e| panic!("extracting {path}: {e:?}"));
            // As `store_index` (the fork's builder, `extraction/index.ts`): each reference is stored with its file and
            // language.
            for r in &mut found.unresolved_references {
                r.file_path.get_or_insert_with(|| path.to_string());
                r.language.get_or_insert(language);
            }
            let files = [record(path, content, &found)];
            store
                .write_batch(&StoreBatch {
                    nodes: &found.nodes,
                    edges: &found.edges,
                    references: &found.unresolved_references,
                    files: &files,
                })
                .expect("write the file's batch");
        }
        let index = SynthIndex { store, root, _dir: dir };
        resolve_store_references(&resolve_store_parallel::store_writer(&index.store), &index.ctx(), None, 1000).expect("resolve");
        index
    }

    /// A fresh `StoreContext` over the store and the root.
    pub fn ctx(&self) -> StoreContext<'_> {
        StoreContext::new(&self.store, self.root.clone())
    }

    /// `synthesize_store` over the store: the count it returns.
    pub fn synthesize(&self) -> usize {
        synthesize_store(&self.store, &self.ctx()).expect("synthesize the store")
    }

    /// Every stored edge whose metadata has `synthesizedBy`, in node order (kind, then the store's file, line, id
    /// order) and each node's outgoing-edge order.
    pub fn synthesized(&self) -> Vec<Edge> {
        let mut out = Vec::new();
        for kind in NodeKind::ALL {
            for n in self.store.nodes_by_kind(*kind).expect("read nodes") {
                let edges = self.store.edges_out(&n.id, &[]).expect("read edges");
                out.extend(edges.into_iter().filter(|e| {
                    e.metadata
                        .as_ref()
                        .is_some_and(|m| m.contains_key("synthesizedBy"))
                }));
            }
        }
        out
    }

}
