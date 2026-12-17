//! The registered Pascal synthesis pass links a unit to its form and leaves an orphan alone.

use graph_api::FileWrites;
use graph_data::StoreBatch;
use graph_memory::MemoryGraph;
use resolve_context_memory::MemoryContext;
use shared_model::fixtures::node;
use resolve_synthesis::synth_passes;
use resolve_synthesis_graph::{StoreSynthesisGraph, SynthesisGraph};
use shared_model::{EdgeKind, FileRecord, Language, NodeKind};

// Fork callback-synthesizer.ts:3666-3688, 5371.
#[test]
fn zit_form_file_link() {
    let mut ctx = MemoryContext::default();
    let db = MemoryGraph::default();
    for (id, path) in [("unit", "Form1.pas"), ("form", "Form1.dfm"), ("orphan", "Orphan.dfm")] {
        ctx.add_file(path, "");
        let file = node(id, NodeKind::File, path, path, path, Language::Pascal, 1);
        ctx.add_node(file.clone());
        db.write_batch(&StoreBatch {
            nodes: &[file],
            files: &[FileRecord {
                path: path.into(), content_hash: "h".into(), language: Language::Pascal, size: 0,
                modified_at: 0, indexed_at: 0, node_count: 1, errors: None, generated: None,
            }],
            ..Default::default()
        }).unwrap();
    }
    let pass = synth_passes().iter().find(|p| p.name == "pascalEdges").expect("pascalEdges must be registered");
    let graph = StoreSynthesisGraph::new(&db);
    assert!((pass.gate)(&graph.file_languages()));
    let edges = (pass.run)(&graph, &ctx);
    assert_eq!(edges.len(), 1);
    assert_eq!(
        (edges[0].source.as_str(), edges[0].target.as_str(), edges[0].kind),
        ("unit", "form", EdgeKind::References)
    );
    let metadata = edges[0].metadata.as_ref().unwrap();
    assert_eq!(metadata.get("synthesizedBy").and_then(|v| v.as_str()), Some("pascal-form"));
    assert_eq!(metadata.get("registeredAt").and_then(|v| v.as_str()), Some("Form1.pas"));
}
