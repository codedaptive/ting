//! A Go project for the go-implements tests (fork 4fdda779, callback-synthesizer.ts:1132-1482): types and their
//! methods, embedding edges and failed `extends` rows in a real store, files in a `MemoryContext`.

use ::resolve_context_memory::MemoryContext;
use shared_model::fixtures::node;
use ::shared_model::{Edge, EdgeKind, Language, Node, NodeKind, ReferenceKind, UnresolvedReference};
use graph_memory::MemoryGraph;
use graph_api::{FileWrites, ReferenceReads, ReferenceWrites};
use graph_data::{ReferenceKey, StoreBatch};

use resolve_go_implements::go_implements_edges;

use resolve_synthesis_graph::StoreSynthesisGraph;

#[derive(Default)]
pub(super) struct Go {
    pub(super) nodes: Vec<Node>,
    edges: Vec<Edge>,
    references: Vec<UnresolvedReference>,
    ctx: MemoryContext,
}

impl Go {
    /// A Go type named `id` at `file:line`, `contains` one method per `(name, signature)` on the lines after it.
    pub(super) fn ty(mut self, id: &str, kind: NodeKind, file: &str, line: u32, methods: &[(&str, &str)]) -> Go {
        self.nodes.push(node(id, kind, id, id, file, Language::Go, line));
        for (offset, (name, signature)) in (1..).zip(methods) {
            let method_id = format!("{id}::{name}");
            let mut method = node(&method_id, NodeKind::Method, name, &method_id, file, Language::Go, line + offset);
            method.signature = Some(signature.to_string());
            self.nodes.push(method);
            self.edges.push(edge(id, &method_id, EdgeKind::Contains));
        }
        self
    }

    /// A declared `extends` edge: `from` embeds `to`.
    pub(super) fn embed(mut self, from: &str, to: &str) -> Go {
        self.edges.push(edge(from, to, EdgeKind::Extends));
        self
    }

    /// A failed `extends` row of `from` naming `name` at `file:line`.
    pub(super) fn outside(mut self, from: &str, name: &str, file: &str, line: u32) -> Go {
        self.references.push(UnresolvedReference {
            from_node_id: from.into(),
            reference_name: name.into(),
            reference_kind: ReferenceKind::Edge(EdgeKind::Extends),
            line,
            column: 1,
            file_path: Some(file.into()),
            language: Some(Language::Go),
            candidates: None,
            row_id: None,
        });
        self
    }

    /// A file's text, line 1 first.
    pub(super) fn file(mut self, path: &str, text: &str) -> Go {
        self.ctx.add_file(path, text);
        self
    }

    /// The pass's edges over the project.
    pub(super) fn edges(self) -> Vec<Edge> {
        self.run(|graph, ctx| go_implements_edges(graph, ctx))
    }

    /// `f` over a store holding the project, its references parked as failed, as resolution leaves them.
    fn run<R>(self, f: impl FnOnce(&StoreSynthesisGraph, &MemoryContext) -> R) -> R {
        let temp = MemoryGraph::default();
        let batch = StoreBatch { nodes: &self.nodes, edges: &self.edges, references: &self.references, ..StoreBatch::default() };
        temp.write_batch(&batch).unwrap();
        let pending = temp.pending_references_after(0, 100, None).unwrap();
        temp.park_references_by_key(&pending.iter().map(ReferenceKey::from).collect::<Vec<_>>()).unwrap();
        f(&StoreSynthesisGraph::new(&temp), &self.ctx)
    }
}

fn edge(source: &str, target: &str, kind: EdgeKind) -> Edge {
    Edge { source: source.into(), target: target.into(), kind, metadata: None, line: None, column: None, provenance: None }
}
