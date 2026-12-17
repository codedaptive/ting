use graph_api::FileWrites;
use graph_data::StoreBatch;
use graph_memory::MemoryGraph;
use resolve_context_memory::MemoryContext;
use shared_model::{FileRecord, Language};

#[test]
fn revision_and_names() {
    let g = MemoryGraph::default();
    let mut ctx = MemoryContext::default();
    let text = "def foo(): return 1\n";
    ctx.add_file("p/f.py", text);
    let mut f = FileRecord {
        path: "p/f.py".into(),
        content_hash: "old".into(),
        size: 1,
        modified_at: 0,
        indexed_at: 0,
        node_count: 0,
        language: Language::Python,
        errors: None,
        generated: None,
    };
    g.write_batch(&StoreBatch {
        files: &[f.clone()],
        ..Default::default()
    })
    .unwrap();
    let u = resolve_paths::units(&g, &ctx).unwrap();
    assert_eq!(u.folders["p/f.py"], "p");
    assert!(u.reasons.iter().any(|(kind, _)| kind == "stale"));
    f.content_hash = source_hash::hash_content(text);
    g.write_batch(&StoreBatch {
        files: &[f],
        ..Default::default()
    })
    .unwrap();
    assert!(!resolve_paths::units(&g, &ctx)
        .unwrap()
        .reasons
        .iter()
        .any(|(kind, _)| kind == "stale"));
}

#[test]
fn exported_through_root() {
    let graph = MemoryGraph::default();
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "[package]\nname = \"model\"\n");
    let mut files = Vec::new();
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for (path, src) in [
        (
            "src/lib.rs",
            "mod hidden;\npub use hidden::shown;\npub(crate) use hidden::secret;\npub mod visible;",
        ),
        ("src/hidden.rs", "pub fn shown() {}\npub fn secret() {}"),
        ("src/visible.rs", "pub fn outward() {}"),
    ] {
        ctx.add_file(path, src);
        files.push(FileRecord {
            path: path.into(),
            content_hash: source_hash::hash_content(src),
            size: 1,
            modified_at: 0,
            indexed_at: 0,
            node_count: 1,
            language: Language::Rust,
            errors: None,
            generated: None,
        });
        for (i, line) in src.lines().enumerate() {
            let Some((name, _)) = line.strip_prefix("pub fn ").and_then(|s| s.split_once('(')) else {
                continue;
            };
            edges.push(
                serde_json::from_value(serde_json::json!({
                    "source":format!("file:{path}"),"target":name,"kind":"contains",
                    "metadata":{"functionFacts":{"version":shared_model::facts::FUNCTION_FACTS_VERSION,"public":true,"test":false,"identifiers":[]}}
                }))
                .unwrap(),
            );
            nodes.push(
                serde_json::from_value(serde_json::json!({
                    "id":name,"kind":"function","language":"rust","name":name,"qualifiedName":name,
                    "filePath":path,"startLine":i+1,"endLine":i+1,"startColumn":0,"endColumn":0,"updatedAt":0
                }))
                .unwrap(),
            );
        }
    }
    edges.push(
        serde_json::from_value(serde_json::json!({
            "source":"file:src/lib.rs","target":"mod","kind":"contains",
            "metadata":{"fileFacts":shared_model::facts::FileFacts{modules:vec!["visible".into()],..Default::default()}}
        }))
        .unwrap(),
    );
    graph
        .write_batch(&StoreBatch {
            nodes: &nodes,
            edges: &edges,
            files: &files,
            ..Default::default()
        })
        .unwrap();
    let units = resolve_paths::units(&graph, &ctx).unwrap();
    assert_eq!(units.public, ["shown".into(), "outward".into()].into());
}

#[test]
fn changed_revision() {
    let g = MemoryGraph::default();
    let mut u = resolve_paths::units(&g, &MemoryContext::default()).unwrap();
    u.revision = Some(u64::MAX);
    let read = resolve_paths::read(&g, u, |_, _, _, _| false).unwrap();
    assert!(read.nodes.is_empty() && read.edges.is_empty());
    assert_eq!(read.units.reasons[0].0, "cut-short");
}
