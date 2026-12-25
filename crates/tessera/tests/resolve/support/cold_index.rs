use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use ::extract::{extract_file, extract_language_source};
use ::resolve::store_driver::{resolve_cold_in_memory, resolve_store_references, ColdResolveOutput};
use ::resolve_base::context::ColdContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::store_context::{MemoBounds, StoreContext};
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::{Edge, FileRecord, FileSource, Language, Node, UnresolvedReference};
use ::source_files::detect_language;
use ::store::location::DATABASE_FILENAME;
use ::store::reference_tail::{member_tail, reference_name_tail};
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

type Key = (String, String, String, u32, u32);

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub targets: BTreeSet<(String, String)>,
    pub parked: BTreeSet<String>,
}

struct FileRanges {
    nodes: Range<usize>,
    edges: Range<usize>,
    refs: Range<usize>,
}

pub struct ColdIndex {
    dir: TempDir,
    root: PathBuf,
    pub nodes: Vec<Node>,
    edges: Vec<Edge>,
    records: Vec<FileRecord>,
    refs: Vec<UnresolvedReference>,
    ranges: Vec<FileRanges>,
    result: ColdResolveOutput,
    source: Option<Arc<dyn FileSource>>,
}

fn cold_context(root: &Path, source: &Option<Arc<dyn FileSource>>, nodes: &[Node], records: &[FileRecord], edges: &[Edge], refs: &[UnresolvedReference]) -> ColdContext {
    match source {
        Some(source) => ColdContext::with_source(root, nodes, records, edges, refs, Arc::clone(source)),
        None => ColdContext::new(root, nodes, records, edges, refs),
    }
}

impl ColdIndex {
    pub fn new(files: &[(&str, &str)], declared: &[&str], workers: usize, batch: usize) -> Self {
        Self::with_source(files, declared, workers, batch, None)
    }

    pub fn with_source(files: &[(&str, &str)], declared: &[&str], workers: usize, batch: usize, source_files: Option<&[(&str, &str)]>) -> Self {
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
        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        let mut records = Vec::new();
        let mut refs = Vec::new();
        let mut ranges = Vec::new();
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
            let node_start = nodes.len();
            let edge_start = edges.len();
            let ref_start = refs.len();
            for r in &mut found.unresolved_references {
                r.file_path.get_or_insert_with(|| path.to_string());
                r.language.get_or_insert(language);
                r.row_id = Some(i64::try_from(refs.len() + 1).unwrap());
                refs.push(r.clone());
            }
            records.push(FileRecord {
                path: path.to_string(), content_hash: format!("{:x}", content.len()), language,
                size: content.len() as u64, modified_at: 0, indexed_at: 0,
                node_count: found.nodes.len() as u32, errors: None,
                test_level: declared.contains(path).then(|| "zit".to_string()), generated: None,
            });
            nodes.extend(found.nodes);
            edges.extend(found.edges);
            ranges.push(FileRanges { nodes: node_start..nodes.len(), edges: edge_start..edges.len(), refs: ref_start..refs.len() });
        }
        let ctx = cold_context(&root, &source, &nodes, &records, &edges, &refs);
        let result = resolve_cold_in_memory(&ctx, &refs, workers, batch, &mut |_| {}).unwrap();
        Self { dir, root, nodes, edges, records, refs, ranges, result, source }
    }

    pub fn store_and_failed_context(&self, batch: usize) -> (Store, ColdContext, PathBuf, usize) {
        let sqlite = Store::open_writer(&self.dir.0.join("sqlite").join(DATABASE_FILENAME)).unwrap();
        for (record, ranges) in self.records.iter().zip(&self.ranges) {
            sqlite.write_batch(&StoreBatch {
                nodes: &self.nodes[ranges.nodes.clone()], edges: &self.edges[ranges.edges.clone()],
                references: &self.refs[ranges.refs.clone()], files: std::slice::from_ref(record),
            }).unwrap();
        }
        let resolved = {
            let _scope = sqlite.test_scope().unwrap();
            let ctx = match &self.source {
                Some(source) => StoreContext::with_source(&sqlite, self.root.clone(), MemoBounds::default(), Arc::clone(source)),
                None => StoreContext::new(&sqlite, self.root.clone()),
            };
            resolve_store_references(&sqlite, &ctx, Some(&JsImportResolver::new()), batch).unwrap()
        };
        let context = cold_context(&self.root, &self.source, &self.nodes, &self.records, &self.edges, &self.result.failed_refs);
        (sqlite, context, self.root.clone(), resolved.stats.resolved)
    }

    pub fn sync_context(&self, old: &Self, changes: &[::resolve::DefinitionChange]) -> ColdContext {
        let changed: HashSet<_> = changes.iter().map(|change| &change.path).collect();
        let unchanged: HashSet<_> = old.nodes.iter()
            .filter(|node| !changed.contains(&node.file_path))
            .map(|node| &node.id)
            .collect();
        let pairs: BTreeMap<_, _> = changes.iter()
            .flat_map(|change| ::resolve::pair_nodes(&change.before, &change.after))
            .collect();
        let mut edges = self.edges.clone();
        for edge in &old.result.resolved_edges {
            if !unchanged.contains(&edge.source) { continue; }
            let mut kept = edge.clone();
            if !unchanged.contains(&edge.target) {
                let Some(target) = pairs.get(&edge.target) else { continue };
                kept.target.clone_from(target);
            }
            edges.push(kept);
        }
        let refs: Vec<_> = self.refs.iter()
            .filter(|r| r.file_path.as_ref().is_some_and(|path| changed.contains(path)))
            .chain(old.result.failed_refs.iter().filter(|r| unchanged.contains(&r.from_node_id)))
            .cloned()
            .collect();
        cold_context(&self.root, &self.source, &self.nodes, &self.records, &edges, &refs)
    }

    pub fn outcomes(&self) -> BTreeMap<Key, Outcome> {
        let mut outcomes: BTreeMap<Key, Outcome> = BTreeMap::new();
        for r in &self.result.failed_refs {
            let name = &r.reference_name;
            let tail = reference_name_tail(name, Some(r.reference_kind.as_str()));
            let mut keys = BTreeSet::from([tail.clone()]);
            if tail.starts_with("module:") {
                keys.insert(name.clone());
                if name.contains('.') { keys.insert(member_tail(name).to_string()); }
            }
            let key = (r.file_path.clone().unwrap(), name.clone(), r.reference_kind.as_str().to_string(), r.line, r.column);
            outcomes.entry(key).or_default().parked.extend(keys);
        }
        for edge in &self.result.resolved_edges {
            let Some(meta) = edge.metadata.as_ref() else { continue };
            let Some(name) = meta.get("refName").and_then(|v| v.as_str()) else { continue };
            let kind = meta.get("refKind").and_then(|v| v.as_str()).unwrap_or(edge.kind.as_str());
            let Some(source) = self.nodes.iter().find(|n| n.id == edge.source) else { continue };
            let Some(target) = self.nodes.iter().find(|n| n.id == edge.target) else { continue };
            let key = (source.file_path.clone(), name.to_string(), kind.to_string(), edge.line.unwrap(), edge.column.unwrap());
            outcomes.entry(key).or_default().targets.insert((target.id.clone(), target.name.clone()));
        }
        outcomes
    }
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
    let index = ColdIndex::with_source(files, declared, workers, batch, source_files);
    let (sqlite, _, _, resolved) = index.store_and_failed_context(batch);
    let cold = Store::open_writer(&index.dir.0.join("cold").join(DATABASE_FILENAME)).unwrap();
    cold.with_cold_build(|store| {
        store.write_cold_resolved(&index.nodes, &index.edges, &index.result.resolved_edges, &index.result.failed_refs, &index.records)?;
        store.finish_index_job(&StoreBatch::default(), &[], 1)?;
        Ok(())
    }).unwrap();
    let ids: Vec<_> = index.nodes.iter().map(|n| n.id.as_str()).collect::<HashSet<_>>().into_iter().collect();
    (snapshot(&sqlite, &ids), snapshot(&cold, &ids), resolved)
}
