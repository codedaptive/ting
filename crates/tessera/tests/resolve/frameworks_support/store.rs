// codechi:test rit
//! The store path, as a composition of the parts resolve exposes. Each source file goes through the parsing kernel
//! (`extract_file`) and is written as one `StoreBatch`; the framework registry then detects over the store, the
//! framework extraction runs over each source file (`extract_frameworks`), and its nodes and references are written as
//! batches of their own. The references are converted field by field into the store's `UnresolvedReference`.
//! `resolve_store_references` then resolves the pending references over a `StoreContext`, which uses the default
//! registry, and every node and edge is read back. Hand-made nodes (Objective-C) are written with their file's record.
//!
//! This is explicit test composition of the kernel, the framework extraction and the store driver. It is not the
//! product's extraction or sync wiring; nothing here claims that the product calls `extract_frameworks`.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use ::source_files::detect_language;
use ::extract::extract_file;
use ::resolve::frameworks::extract_frameworks;
use ::resolve::frameworks::FrameworkRegistry;
use ::resolve_base::store_context::StoreContext;
use ::resolve::store_driver::resolve_store_references;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Edge;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Node;
use ::shared::UnresolvedReference;
use ::store::location::DATABASE_FILENAME;
use ::store::Store;
use ::store::StoreBatch;

use super::built::Built;

/// A directory this process created for one run. Dropping it removes that directory and nothing else.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// Bound collision retries so stale fixture directories cannot make a test loop indefinitely.
const MAX_TRIES: u32 = 1000;

/// Creates a fresh directory under `base`, numbered from `next`. Creation is exclusive: a name that already exists
/// (another run's, or anyone's) is never removed or reused, and the number moves on to the next name.
fn claim(base: &Path, next: &AtomicU32) -> TempDir {
    let pid = std::process::id();
    for _ in 0..MAX_TRIES {
        let n = next.fetch_add(1, Ordering::Relaxed);
        let dir = base.join(format!("tessera-frameworks-{pid}-{n}"));
        match std::fs::create_dir(&dir) {
            Ok(()) => return TempDir(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("create {}: {e}", dir.display()),
        }
    }
    panic!("no free fixture folder under {}", base.display());
}

fn temp_dir() -> TempDir {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    claim(&std::env::temp_dir(), &NEXT)
}

fn record(path: &str, content: &str, language: Language, node_count: usize) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: format!("{:x}", content.len()),
        language,
        size: content.len() as u64,
        modified_at: 0,
        indexed_at: 0,
        node_count: node_count as u32,
        errors: None,
        test_level: None,
        generated: None,
        reads_env: None,
    }
}

fn write_file(root: &Path, path: &str, content: &str) {
    let full = root.join(path);
    std::fs::create_dir_all(full.parent().expect("a parent")).expect("create folders");
    std::fs::write(full, content).expect("write the file");
}

/// The store's form of a reference the framework extraction or a test's modelled site made, copied field by field. Neither
/// kind carries a parked tail, so the conversion asserts that rather than dropping it.
pub fn to_store_ref(r: &UnresolvedRef) -> UnresolvedReference {
    assert!(r.name_tail.is_none(), "an extracted reference carries no parked tail");
    UnresolvedReference {
        from_node_id: r.from_node_id.clone(),
        reference_name: r.reference_name.clone(),
        reference_kind: r.reference_kind,
        line: r.line,
        column: r.column,
        file_path: Some(r.file_path.clone()),
        language: Some(r.language),
        candidates: r.candidates.clone(),
        row_id: None,
        ..Default::default()
    }
}

/// What a store run left: the nodes and edges read back, the pending references before and after resolution, and the
/// number of edges the store driver wrote.
pub struct Stored {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub pending_before: Vec<UnresolvedReference>,
    pub pending_after: Vec<UnresolvedReference>,
    pub resolved_edges: usize,
}

/// Runs the store path over `src` and `hand` with no modelled references: `store_run_with_refs` with none.
pub fn store_run(src: &[(&str, &str)], hand: &[(&str, &str, Language, Vec<Node>)]) -> Stored {
    store_run_with_refs(src, hand, &[])
}

/// Runs the store path over `src` (kernel-extracted, then framework-extracted) and `hand` (file, content, language,
/// hand-made nodes), and reads the result back. The default framework registry detects over the store. The `refs` are
/// written as pending references before resolution: the Objective-C references a test models, which the kernel does
/// not extract.
pub fn store_run_with_refs(
    src: &[(&str, &str)],
    hand: &[(&str, &str, Language, Vec<Node>)],
    refs: &[UnresolvedRef],
) -> Stored {
    let dir = temp_dir();
    let root = dir.path().join("root");
    std::fs::create_dir(&root).expect("create the root");
    std::fs::create_dir(dir.path().join("index")).expect("create the index folder");
    let store = Store::open_writer(&dir.path().join("index").join(DATABASE_FILENAME)).expect("open the store");
    let mut paths: Vec<String> = Vec::new();
    for (path, content, language, nodes) in hand {
        write_file(&root, path, content);
        let files = [record(path, content, *language, nodes.len())];
        store
            .write_batch(&StoreBatch {
                nodes,
                files: &files,
                ..StoreBatch::default()
            })
            .expect("write the hand-made file");
        paths.push(path.to_string());
    }
    for (path, content) in src {
        write_file(&root, path, content);
        let language = detect_language(path, Some(content), None, None);
        // A file of no detected language (`package.json`, `Cargo.toml`) or a YAML file is written to disk only and not
        // stored: framework detection reads it from the root, and no resolution here reads a file record for it.
        if matches!(language, Language::Unknown | Language::Yaml) {
            continue;
        }
        let mut found = extract_file(path, content, language)
            .unwrap_or_else(|e| panic!("extracting {path}: {e:?}"));
        for r in &mut found.unresolved_references {
            r.file_path.get_or_insert_with(|| path.to_string());
            r.language.get_or_insert(language);
        }
        let files = [record(path, content, language, found.nodes.len())];
        store
            .write_batch(&StoreBatch {
                nodes: &found.nodes,
                edges: &found.edges,
                references: &found.unresolved_references,
                files: &files,
            })
            .expect("write the file's batch");
        paths.push(path.to_string());
    }
    let registry = FrameworkRegistry::default();
    let detected = {
        let ctx = StoreContext::new(&store, root.clone());
        registry.detect(&ctx)
    };
    for (path, content) in src {
        let language = detect_language(path, Some(content), None, None);
        let found = extract_frameworks(path, content, language, &detected);
        let references: Vec<UnresolvedReference> = found.references.iter().map(to_store_ref).collect();
        if found.nodes.is_empty() && references.is_empty() {
            continue;
        }
        store
            .write_batch(&StoreBatch {
                nodes: &found.nodes,
                references: &references,
                ..StoreBatch::default()
            })
            .expect("write the framework batch");
    }
    if !refs.is_empty() {
        let modelled: Vec<UnresolvedReference> = refs.iter().map(to_store_ref).collect();
        store
            .write_batch(&StoreBatch {
                references: &modelled,
                ..StoreBatch::default()
            })
            .expect("write the modelled references");
    }
    let pending_before = store
        .pending_references_after(0, 100_000, None)
        .expect("read the pending references");
    let ctx = StoreContext::new(&store, root);
    let resolution = resolve_store_references(&store, &ctx, None, 100).expect("resolve the store");
    let pending_after = store
        .pending_references_after(0, 100_000, None)
        .expect("read the pending references");
    let mut nodes: Vec<Node> = Vec::new();
    for path in &paths {
        nodes.extend(store.nodes_by_file(path).expect("read the file's nodes"));
    }
    let ids: Vec<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    let edges = store.edges_out_of(&ids, &[]).expect("read the edges");
    Stored {
        nodes,
        edges,
        pending_before,
        pending_after,
        resolved_edges: resolution.edges,
    }
}

/// The edges of `store_run`, for the tests that assert only edges.
pub fn store_edges(src: &[(&str, &str)], hand: &[(&str, &str, Language, Vec<Node>)]) -> Vec<Edge> {
    store_run(src, hand).edges
}

/// Persists a `Built` run (its nodes, then every edge `create_edges` made) with `StoreBatch`, and reads the edges back.
/// This is the composition for a custom fake framework: the fake resolves in memory through the driver and the store
/// persists the answers. Unlike `store_run`, it does not resolve pending references through the store-backed driver.
pub fn persist(built: &Built) -> Vec<Edge> {
    let dir = temp_dir();
    let store = Store::open_writer(&dir.path().join(DATABASE_FILENAME)).expect("open the store");
    store
        .write_batch(&StoreBatch {
            nodes: built.all_nodes(),
            ..StoreBatch::default()
        })
        .expect("write the nodes");
    store
        .write_batch(&StoreBatch {
            edges: built.all_edges(),
            ..StoreBatch::default()
        })
        .expect("write the edges");
    let ids: Vec<&str> = built.all_nodes().iter().map(|n| n.id.as_str()).collect();
    store.edges_out_of(&ids, &[]).expect("read the edges")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fixture ownership: an existing folder at the next name is left as it is, the run takes a later name, and
    /// dropping the run removes only the folder it created.
    #[test]
    fn frameworks_store_collision_is_skipped_and_only_owned_folders_are_removed() {
        let base = temp_dir();
        let sentinel = base.path().join(format!("tessera-frameworks-{}-0", std::process::id()));
        std::fs::create_dir(&sentinel).expect("the colliding folder");
        std::fs::write(sentinel.join("keep.txt"), "not ours").expect("a file in it");
        let next = AtomicU32::new(0);
        let owned_path = {
            let owned = claim(base.path(), &next);
            assert_ne!(owned.path(), sentinel.as_path(), "a taken name is never claimed");
            assert!(owned.path().is_dir(), "the claimed folder exists");
            owned.path().to_path_buf()
        };
        assert!(!owned_path.exists(), "the run removes the folder it created");
        assert_eq!(
            std::fs::read_to_string(sentinel.join("keep.txt")).expect("the colliding file survives"),
            "not ours"
        );
    }
}
