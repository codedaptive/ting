use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use ::extract::{extract_file, extract_language_source};
use ::resolve::store_driver::{resolve_cold_in_memory, resolve_store_references};
use ::resolve_base::context::ColdContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::store_context::{MemoBounds, StoreContext};
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::{Edge, FileRecord, FileSource, Language};
use ::source_files::detect_language;
use ::store::location::DATABASE_FILENAME;
use ::store::{Store, StoreBatch};
use rusqlite::{types::Value, Connection};

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[derive(Debug, PartialEq)]
pub struct Snapshot {
    pub edges: Vec<String>,
    pub references: Vec<String>,
}

fn snapshot(store: &Store, ids: &[&str]) -> Snapshot {
    let mut edges: Vec<_> = store.edges_out_of(ids, &[]).unwrap().iter().map(|e: &Edge| {
        let meta = e.metadata.as_ref().map(|m| serde_json::Value::Object(m.clone()).to_string());
        format!("{} {} -> {} @{:?}:{:?} {:?} {:?}", e.kind.as_str(), e.source, e.target, e.line, e.column, meta, e.provenance)
    }).collect();
    edges.sort();
    let db = Connection::open(store.path()).unwrap();
    let mut query = db.prepare("SELECT from_node_id, reference_name, reference_kind, line, col, file_path, language, status FROM unresolved_refs").unwrap();
    let mut references: Vec<_> = query.query_map([], |row| {
        (0..8).map(|i| row.get::<_, Value>(i)).collect::<Result<Vec<_>, _>>()
    }).unwrap().map(|row| format!("{:?}", row.unwrap())).collect();
    references.sort();
    Snapshot { edges, references }
}

pub fn cold_index(files: &[(&str, &str)], declared: &[&str], workers: usize, batch: usize) -> (Snapshot, Snapshot, usize) {
    cold_index_with_source(files, declared, workers, batch, None)
}

pub fn cold_index_with_source(files: &[(&str, &str)], declared: &[&str], workers: usize, batch: usize, source_files: Option<&[(&str, &str)]>) -> (Snapshot, Snapshot, usize) {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = TempDir(std::env::temp_dir().join(format!("tessera-cold-resolve-{}-{n}", std::process::id())));
    let root = dir.0.join("root");
    std::fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    let source = source_files.map(|source_files| -> Arc<dyn FileSource> {
        let fixture = FileSourceFixture {
            files: source_files.iter().map(|(path, content)| (path.to_string(), content.as_bytes().to_vec())).collect(),
            links: vec![],
            dirs: vec![],
            others: vec![],
            unnamed: vec![],
            unnamed_links: vec![],
        };
        Arc::new(MemoryFileSource::from_fixture(&root, &fixture, None, false))
    });
    if source.is_none() {
        for (path, content) in files {
            let full = root.join(path);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(full, content).unwrap();
        }
    }
    let sqlite = Store::open_writer(&dir.0.join("sqlite").join(DATABASE_FILENAME)).unwrap();
    let cold = Store::open_writer(&dir.0.join("cold").join(DATABASE_FILENAME)).unwrap();
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let mut records = Vec::new();
    let mut refs = Vec::new();
    for (path, content) in files {
        let language = detect_language(path, Some(content), None, None);
        if matches!(language, Language::Unknown | Language::Yaml) || path.ends_with(".csproj") || path.ends_with(".vbproj") || path.ends_with(".props") {
            continue;
        }
        let extraction = if matches!(language, Language::Vbnet | Language::Razor) {
            extract_language_source(path, content, language)
        } else {
            match extract_file(path, content, language) {
                Err(::extract_base::KernelError::Unsupported(_)) => extract_language_source(path, content, language),
                result => result,
            }
        };
        let mut found = extraction.unwrap_or_else(|e| panic!("extracting {path}: {e:?}"));
        for r in &mut found.unresolved_references {
            r.file_path.get_or_insert_with(|| path.to_string());
            r.language.get_or_insert(language);
            r.row_id = Some(i64::try_from(refs.len() + 1).unwrap());
            refs.push(r.clone());
        }
        let record = FileRecord {
            path: path.to_string(), content_hash: format!("{:x}", content.len()), language,
            size: content.len() as u64, modified_at: 0, indexed_at: 0,
            node_count: found.nodes.len() as u32, errors: None,
            test_level: declared.contains(path).then(|| "zit".to_string()), generated: None,
        };
        sqlite.write_batch(&StoreBatch { nodes: &found.nodes, edges: &found.edges, references: &found.unresolved_references, files: std::slice::from_ref(&record) }).unwrap();
        nodes.extend(found.nodes);
        edges.extend(found.edges);
        records.push(record);
    }
    let resolved = {
        let _scope = ::store::FileReads::test_scope(&sqlite).unwrap();
        let ctx = match &source {
            Some(source) => StoreContext::with_source(&sqlite, root.clone(), MemoBounds::default(), Arc::clone(source)),
            None => StoreContext::new(&sqlite, root.clone()),
        };
        resolve_store_references(&sqlite, &ctx, Some(&JsImportResolver::new()), batch).unwrap()
    };
    let ctx = match source {
        Some(source) => ColdContext::with_source(&root, &nodes, &records, &edges, &refs, source),
        None => ColdContext::new(&root, &nodes, &records, &edges, &refs),
    };
    let result = resolve_cold_in_memory(&ctx, &refs, workers, batch, &mut |_| {}).unwrap();
    cold.with_cold_build(|store| {
        store.write_cold_resolved(&nodes, &edges, &result.resolved_edges, &result.failed_refs, &records)?;
        store.finish_index_job(&StoreBatch::default(), &[], 1)?;
        Ok(())
    }).unwrap();
    let ids: Vec<_> = nodes.iter().map(|n| n.id.as_str()).collect::<HashSet<_>>().into_iter().collect();
    (snapshot(&sqlite, &ids), snapshot(&cold, &ids), resolved.stats.resolved)
}
