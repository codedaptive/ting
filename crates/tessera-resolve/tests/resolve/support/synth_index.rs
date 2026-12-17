//! A project indexed into a real store in a temp folder, kept open for callback-edge synthesis: the store-keeping
//! variant of `store_index`. Files are written under a root, each file's extraction (`extract_language_source`, the
//! language step of a cold index: the kernel, or the markup extractor for Svelte and the other markup languages) is
//! written as one batch, the pending references are resolved by `resolve_store_references` over a `StoreContext`, and the temp folder, the
//! `Store` and the root stay alive so a test can run one synthesis pass (`run`, over `graph` and `ctx`) or the whole
//! store entry (`synthesize`) and read the synthesized edges back through public `Store` reads (`synthesized`).
//! `with_frameworks` adds the detected frameworks' extraction to each file, as a cold index does.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use ::source_model::detect_language;
use ::extract_language::extract_language_source;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_resolver::JsImportResolver;
use ::resolve_base_store::StoreContext;
use ::resolve_store_driver::resolve_store_references;
use ::resolve_synthesis::synthesize_store;
use ::resolve_synthesis_graph::{StoreSynthesisGraph, SynthesisGraph};
use ::resolve_frameworks::{extract_frameworks, FrameworkRegistry};
use ::resolve_framework_api::FrameworkResolver;
use ::resolve_context_memory::MemoryContext;
use std::sync::Arc;
use ::shared_model::{Edge, EdgeKind, FileRecord, Node, NodeKind, UnresolvedReference};
use ::store_location::DATABASE_FILENAME;
use ::store_handle::Store;
use ::graph_data::StoreBatch;

/// One synthesis pass, as `::resolve_synthesis_graph::SynthPass::run` holds it.
pub type PassFn = fn(&dyn SynthesisGraph, &dyn ResolutionContext) -> Vec<Edge>;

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

/// The edge's metadata as JSON text: key order and values at once (serde_json keeps insertion order here).
pub fn metadata_json(edge: &Edge) -> String {
    serde_json::to_string(edge.metadata.as_ref().expect("synthesized metadata"))
        .expect("metadata as JSON")
}

impl SynthIndex {
    /// Indexes `files` into a fresh store and resolves it, with a `JsImportResolver` asked first when `with_imports`.
    pub fn new(files: &[(&str, &str)], with_imports: bool) -> Self {
        Self::build(files, &[], with_imports, &[])
    }

    /// As `new` with imports, plus framework extraction as a cold index runs it: the default registry detects over the
    /// project's files (sync's `detect_framework_names_stamped`), and each file's batch gains the detected frameworks' nodes
    /// and references (sync's `append_frameworks`); the references are resolved with the other extracted references.
    /// `disk` files (a `package.json`) are added to the detection project and written under the root for the resolvers' reads; they are not extracted or stored.
    pub fn with_frameworks(files: &[(&str, &str)], disk: &[(&str, &str)]) -> Self {
        let mut project = MemoryContext::default();
        for (path, content) in files.iter().chain(disk) {
            project.add_file(path, content);
        }
        Self::build(files, disk, true, &FrameworkRegistry::default().detect(&project))
    }

    fn build(
        files: &[(&str, &str)],
        disk: &[(&str, &str)],
        with_imports: bool,
        frameworks: &[Arc<dyn FrameworkResolver>],
    ) -> Self {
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
            let added = extract_frameworks(path, content, language, frameworks);
            assert!(added.failures.is_empty(), "framework extraction of {path}");
            found.nodes.extend(added.nodes);
            // As index's `framework_reference`: the framework's reference carries its own file and language.
            found.unresolved_references.extend(added.references.into_iter().map(|r| UnresolvedReference {
                from_node_id: r.from_node_id,
                reference_name: r.reference_name,
                reference_kind: r.reference_kind,
                line: r.line,
                column: r.column,
                file_path: Some(r.file_path),
                language: Some(r.language),
                candidates: r.candidates,
                row_id: r.row_id,
            }));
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
        for (path, content) in disk {
            std::fs::write(root.join(path), content).expect("write the disk file");
        }
        let index = SynthIndex {
            store,
            root,
            _dir: dir,
        };
        let imports = JsImportResolver::new();
        let imports: Option<&dyn ::resolve_base_model::driver::ImportStrategy> =
            with_imports.then_some(&imports as _);
        resolve_store_references(&resolve_store_parallel::store_writer(&index.store), &index.ctx(), imports, 1000).expect("resolve");
        index
    }

    pub fn store(&self) -> &Store {
        &self.store
    }

    /// A fresh `StoreContext` over the store and the root.
    pub fn ctx(&self) -> StoreContext<'_> {
        StoreContext::new(&self.store, self.root.clone())
    }

    /// The synthesis graph over the store.
    pub fn graph(&self) -> StoreSynthesisGraph<'_> {
        StoreSynthesisGraph::new(&self.store)
    }

    /// One pass over this index's graph and a fresh context, nothing written.
    pub fn run(&self, pass: PassFn) -> Vec<Edge> {
        pass(&self.graph(), &self.ctx())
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

    /// The stored `calls` edges out of `id`.
    pub fn calls_out(&self, id: &str) -> Vec<Edge> {
        self.store
            .edges_out(id, &[EdgeKind::Calls])
            .expect("read edges")
    }

    /// The one node with this qualified name and kind.
    pub fn node(&self, qualified: &str, kind: NodeKind) -> Node {
        let found: Vec<Node> = self
            .store
            .nodes_by_qualified_name(qualified)
            .expect("read nodes")
            .into_iter()
            .filter(|n| n.kind == kind)
            .collect();
        assert_eq!(found.len(), 1, "one {kind} {qualified}: {found:?}");
        found.into_iter().next().expect("the node")
    }

    /// The nodes named `name` in `file` that are not files or imports, by start line.
    pub fn nodes_named(&self, name: &str, file: &str) -> Vec<Node> {
        let mut found: Vec<Node> = self
            .store
            .nodes_by_name(name)
            .expect("read nodes")
            .into_iter()
            .filter(|n| n.file_path == file && !matches!(n.kind, NodeKind::File | NodeKind::Import))
            .collect();
        found.sort_by_key(|n| n.start_line);
        found
    }

    /// `file:line` of the node `id`, or `?id` when it is not stored.
    pub fn at(&self, id: &str) -> String {
        match self.store.node_by_id(id).expect("read a node") {
            Some(n) => format!("{}:{}", n.file_path, n.start_line),
            None => format!("?{id}"),
        }
    }

    /// Each edge as `(source at, target at)`.
    pub fn pairs(&self, edges: &[Edge]) -> Vec<(String, String)> {
        edges
            .iter()
            .map(|e| (self.at(&e.source), self.at(&e.target)))
            .collect()
    }
}
