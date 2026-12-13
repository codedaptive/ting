//! The registered Pascal synthesis pass links a unit to its form and leaves an orphan alone.

use resolve_base::context::{MemoryContext, ResolutionContext};
use resolve_base::test_support::node;
use resolve_synthesis::synth_passes;
use resolve_synthesis_graph::SynthesisGraph;
use shared::{Edge, EdgeKind, Language, Node, NodeKind};
use std::collections::BTreeSet;

struct Graph<'a>(&'a MemoryContext);
impl SynthesisGraph for Graph<'_> {
    fn nodes_of_kind(&self, kind: NodeKind) -> Vec<Node> {
        self.0.get_all_files().iter().flat_map(|p| self.0.get_nodes_in_file(p)).filter(|n| n.kind == kind).collect()
    }
    fn edges_out(&self, _: &str, _: &[EdgeKind]) -> Vec<Edge> {
        vec![]
    }
    fn edges_in(&self, _: &str, _: &[EdgeKind]) -> Vec<Edge> {
        vec![]
    }
    fn node_by_id(&self, id: &str) -> Option<Node> {
        self.0.get_node_by_id(id)
    }
    fn nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.0.get_nodes_by_name(name)
    }
    fn file_languages(&self) -> BTreeSet<Language> {
        BTreeSet::from([Language::Pascal])
    }
}

// Fork callback-synthesizer.ts:3666-3688, 5371.
#[test]
fn zit_form_file_link() {
    let mut ctx = MemoryContext::default();
    for (id, path) in [("unit", "Form1.pas"), ("form", "Form1.dfm"), ("orphan", "Orphan.dfm")] {
        ctx.add_file(path, "");
        ctx.add_node(node(id, NodeKind::File, path, path, path, Language::Pascal, 1));
    }
    let pass = synth_passes().iter().find(|p| p.name == "pascalEdges").expect("pascalEdges must be registered");
    let graph = Graph(&ctx);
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
