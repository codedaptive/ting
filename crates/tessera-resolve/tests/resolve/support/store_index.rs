//! A project indexed into a real store in a temp folder: files on disk under a root, each file's extraction written
//! as one batch (as the builder does), the pending references resolved by `resolve_store_references` over a
//! `StoreContext`, and every stored edge read back. A C# or VB.NET project file (`.csproj`, `.vbproj`, `.props`), a
//! file of no detected language (`Cargo.toml`, `go.mod`, `package.json`) and a YAML file (`pubspec.yaml`) are written
//! to disk only and not stored: the rules read them from the root. The fork's index keeps no node for the first two
//! and only a file record for YAML (grammars.ts:814), which no resolution here reads.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use ::source_model::detect_language;
use ::extract_base::kernel_parse::extract_file;
use ::extract_language::extract_language_source;
use ::resolve_base_resolver::JsImportResolver;
use ::resolve_base_store::StoreContext;
use ::resolve_store_driver::resolve_store_references;
use ::resolve_store_results::StoreResolution;
use ::shared_model::Edge;
use ::shared_model::FileRecord;
use ::store_location::DATABASE_FILENAME;
use ::store_handle::Store;
use ::graph_data::StoreBatch;

/// What a store run left: every stored edge, the nodes extraction made, and the run's counts.
pub struct StoreIndex {
    pub edges: Vec<Edge>,
    pub nodes: Vec<::shared_model::Node>,
    pub outcome: StoreResolution,
}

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
    let dir = std::env::temp_dir().join(format!("tessera-resolve-it-{}-{n}", std::process::id()));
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

/// Indexes `files` into a fresh store and resolves it, `batch_size` references at a time, with a `JsImportResolver`
/// asked first when `with_imports`.
pub fn store_index(files: &[(&str, &str)], with_imports: bool, batch_size: usize) -> StoreIndex {
    let dir = temp_dir();
    let root = dir.0.join("root");
    let store =
        Store::open_writer(&dir.0.join("index").join(DATABASE_FILENAME)).expect("open the store");
    let mut ids: Vec<String> = Vec::new();
    let mut nodes = Vec::new();
    for (path, content) in files {
        let full = root.join(path);
        std::fs::create_dir_all(full.parent().expect("a parent")).expect("create folders");
        std::fs::write(&full, content).expect("write the file");
        if path.ends_with(".csproj") || path.ends_with(".vbproj") || path.ends_with(".props") {
            continue;
        }
        let language = detect_language(path, Some(content), None);
        if matches!(language, ::shared_model::Language::Unknown | ::shared_model::Language::Yaml) {
            continue;
        }
        // VB.NET and Razor are no kernel languages: their extraction is the grammar walker's and the markup reader's.
        // Another language the kernel does not extract (COBOL, CFML) takes the same language step a cold index does.
        let extraction = if matches!(language, ::shared_model::Language::Vbnet | ::shared_model::Language::Razor) {
            extract_language_source(path, content, language)
        } else {
            match extract_file(path, content, language) {
                Err(::extract_base::KernelError::Unsupported(_)) => extract_language_source(path, content, language),
                kernel => kernel,
            }
        };
        let mut found = extraction.unwrap_or_else(|e| panic!("extracting {path}: {e:?}"));
        // As the fork's builder (`extraction/index.ts`, `language: ref.language ?? language`): each reference is
        // stored with its file and language, which the store would otherwise write as `''` and `'unknown'`.
        for r in &mut found.unresolved_references {
            r.file_path.get_or_insert_with(|| path.to_string());
            r.language.get_or_insert(language);
        }
        ids.extend(found.nodes.iter().map(|n| n.id.clone()));
        nodes.extend(found.nodes.iter().cloned());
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
    let ctx = StoreContext::new(&store, root);
    let imports = JsImportResolver::new();
    let imports: Option<&dyn ::resolve_base_model::driver::ImportStrategy> =
        with_imports.then_some(&imports as _);
    let outcome = resolve_store_references(&resolve_store_parallel::store_writer(&store), &ctx, imports, batch_size).expect("resolve");
    let ids: Vec<&str> = ids
        .iter()
        .map(String::as_str)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let edges = store.edges_out_of(&ids, &[]).expect("read the edges");
    StoreIndex { edges, nodes, outcome }
}
