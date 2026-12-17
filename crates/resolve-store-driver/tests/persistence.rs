//! Prerequisites are visible to later batches, and a failed batch makes no writes.

use graph_memory::MemoryGraph;
use resolve_test_project::TempProject;
use graph_api::FileWrites;
use resolve_store_driver::resolve_store_references_with_progress;
mod support;
use support::writer;
use shared_model::fixtures::node;
use shared_model::{EdgeKind, NodeKind};
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_store::StoreContext;
use ::shared_model::FileRecord;
use ::shared_model::Language;
use ::shared_model::UnresolvedReference;
use graph_data::StoreBatch;
use graph_data::GraphError;
use graph_api::ReferenceReads;

const FILES: [(&str, &str); 2] = [
    (
        "A.swift",
        "protocol Runner {}\nstruct MyTool: ParsableCommand, Runner {\n    func run() {}\n}\n",
    ),
    ("B.swift", "func f() {\n    MyTool.main()\n}\n"),
];

/// A conformance to a local protocol and another to an absent protocol, followed by a dependent call.
fn project() -> TempProject<MemoryGraph> {
    let t = TempProject::new("persist-batch", |_| MemoryGraph::default());
    for (path, content) in FILES {
        t.write(path, content);
        let nodes = if path == "A.swift" {
            vec![
                node("runner", NodeKind::Protocol, "Runner", "Runner", path, Language::Swift, 1),
                node("tool", NodeKind::Struct, "MyTool", "MyTool", path, Language::Swift, 2),
            ]
        } else {
            vec![node("f", NodeKind::Function, "f", "f", path, Language::Swift, 1)]
        };
        let names = if path == "A.swift" {
            vec![("tool", "Runner", EdgeKind::Implements), ("tool", "ParsableCommand", EdgeKind::Implements)]
        } else {
            vec![("f", "MyTool.main", EdgeKind::Calls)]
        };
        let references: Vec<_> = names.into_iter().map(|(from, name, kind)| UnresolvedReference {
            from_node_id: from.into(), reference_name: name.into(), reference_kind: kind.into(),
            file_path: Some(path.into()), language: Some(Language::Swift), line: 2, ..Default::default()
        }).collect();
        let record = FileRecord {
            path: path.into(),
            content_hash: "h".into(),
            language: Language::Swift,
            size: content.len() as u64,
            modified_at: 0,
            indexed_at: 0,
            node_count: nodes.len() as u32,
            errors: None,
            generated: None,
        };
        t.store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                edges: &[],
                references: &references,
                files: &[record],
            })
            .expect("write");
    }
    t
}

fn pending(t: &TempProject<MemoryGraph>) -> Vec<UnresolvedReference> {
    t.store
        .pending_references_after(0, 100, None)
        .expect("read")
}

fn id_of(ctx: &StoreContext<'_>, name: &str) -> String {
    ctx.get_nodes_by_name(name).first().expect(name).id.clone()
}

#[test]
fn a_read_error_stops_at_the_last_successfully_reported_batch() {
    for fail_after in [0, 1] {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        let count = pending(&t).len();
        assert!(count > 1);
        let fail = || ctx.errors.keep::<()>(Err(GraphError::ReadOnly));
        if fail_after == 0 {
            fail();
        }
        let mut ticks = vec![];
        let result = resolve_store_references_with_progress(&writer(&t.store), &ctx, None, 1, &mut |n| {
            ticks.push(n);
            fail();
        });
        assert!(matches!(result, Err(GraphError::ReadOnly)));
        assert_eq!(pending(&t).len(), count - fail_after);
        assert_eq!(ticks.len(), fail_after);
        assert!(ctx.errors.take().is_none());
    }
}

#[test]
fn prerequisite_writes_invalidate_both_cached_supertype_answers() {
    let t = project();
    let ctx = StoreContext::new(&t.store, t.root());
    let tool = id_of(&ctx, "MyTool");
    assert!(ctx.get_supertype_nodes(&tool).is_empty());
    assert_eq!(ctx.get_unresolved_supertype_names(&tool), ["ParsableCommand", "Runner"]);
    let out = resolve_store_references_with_progress(&writer(&t.store), &ctx, None, 1, &mut |_| {}).unwrap();
    assert_eq!(ctx.get_unresolved_supertype_names(&tool), ["ParsableCommand"]);
    let names: Vec<_> = ctx.get_supertype_nodes(&tool).into_iter().map(|n| n.name).collect();
    assert_eq!(names, ["Runner"]);
    assert_eq!(out.deleted, out.stats.resolved);
    assert_eq!(out.parked, out.stats.unresolved);
    assert!(pending(&t).is_empty());
}
