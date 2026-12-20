// codechi:test rit
//! `persist_batch`: a kept store error writes nothing; a type-member edge that repeats a resolved edge loses to it;
//! resolved rows are deleted and failed ones parked, so a node's remaining supertype rows are its unresolved ones;
//! the context's supertype answers a batch changes are read again after it.

use super::persist_batch::persist_batch;
use super::StoreResolution;
use ::extract::extract_file;
use ::resolve_base::context::ResolutionContext;
use crate::driver::ReferenceResolver;
use ::resolve_base::store_context::StoreContext;
use ::resolve_base::test_support::TempStore;
use ::shared::EdgeKind;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::UnresolvedReference;
use ::store::StoreBatch;
use ::store::StoreError;

const FILES: [(&str, &str); 2] = [
    (
        "A.swift",
        "protocol Runner {}\nstruct MyTool: ParsableCommand, Runner {\n    func run() {}\n}\n",
    ),
    ("B.swift", "func f() {\n    MyTool.main()\n}\n"),
];

/// The two Swift files extracted into a store, each reference stored with its file and language.
fn project() -> TempStore {
    let t = TempStore::new("persist-batch");
    for (path, content) in FILES {
        t.write(path, content);
        let mut found = extract_file(path, content, Language::Swift).expect("extract");
        for r in &mut found.unresolved_references {
            r.file_path = Some(path.into());
            r.language = Some(Language::Swift);
        }
        let record = FileRecord {
            path: path.into(),
            content_hash: "h".into(),
            language: Language::Swift,
            size: content.len() as u64,
            modified_at: 0,
            indexed_at: 0,
            node_count: found.nodes.len() as u32,
            errors: None,
            test_level: None,
            generated: None,
            reads_env: None,
        };
        t.store
            .write_batch(&StoreBatch {
                nodes: &found.nodes,
                edges: &found.edges,
                references: &found.unresolved_references,
                files: &[record],
            })
            .expect("write");
    }
    t
}

fn pending(t: &TempStore) -> Vec<UnresolvedReference> {
    t.store
        .pending_references_after(0, 100, None)
        .expect("read")
}

fn id_of(ctx: &StoreContext<'_>, name: &str) -> String {
    ctx.get_nodes_by_name(name).first().expect(name).id.clone()
}

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn rit_a_kept_store_error_writes_nothing() {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        let resolver = ReferenceResolver::new(&ctx);
        let before = t.store.counts().expect("counts");
        let _: Vec<String> = ctx.keep(Err(StoreError::ReadOnly));
        let mut out = StoreResolution::default();
        let err = persist_batch(&t.store, &ctx, &resolver, &pending(&t), &mut out, &mut |_| {});
        assert!(matches!(err, Err(StoreError::ReadOnly)));
        assert_eq!(t.store.counts().expect("counts"), before);
        assert_eq!(out, StoreResolution::default());
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn rit_a_type_member_edge_that_repeats_a_resolved_edge_loses_to_it() {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        let call = pending(&t)
            .into_iter()
            .find(|r| r.reference_name == "MyTool.main")
            .expect("the static call");
        // A `references` to the type at the call's own site resolves to the edge the failed call also gives.
        let same_site = UnresolvedReference {
            reference_name: "MyTool".into(),
            reference_kind: EdgeKind::References.into(),
            row_id: None,
            ..call.clone()
        };
        t.store
            .write_batch(&StoreBatch {
                references: &[same_site],
                ..StoreBatch::default()
            })
            .expect("write");
        let resolver = ReferenceResolver::new(&ctx);
        let mut out = StoreResolution::default();
        persist_batch(&t.store, &ctx, &resolver, &pending(&t), &mut out, &mut |_| {}).expect("persist");
        let edges = t
            .store
            .edges_out(&call.from_node_id, &[EdgeKind::References])
            .expect("edges");
        let by: Vec<Option<&str>> = edges
            .iter()
            .map(|e| {
                e.metadata
                    .as_ref()
                    .and_then(|m| m.get("resolvedBy")?.as_str())
            })
            .collect();
        assert_eq!(by, [Some("exact-match")]);
        assert_eq!(out.duplicate_edges, 1);
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn rit_resolved_rows_go_and_failed_rows_stay_as_the_unresolved_supertypes() {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        let tool = id_of(&ctx, "MyTool");
        // Before the pass both supertype rows are pending.
        assert_eq!(
            ctx.get_unresolved_supertype_names(&tool),
            ["ParsableCommand", "Runner"]
        );
        let resolver = ReferenceResolver::new(&ctx);
        let mut out = StoreResolution::default();
        persist_batch(&t.store, &ctx, &resolver, &pending(&t), &mut out, &mut |_| {}).expect("persist");
        assert_eq!(
            ctx.get_unresolved_supertype_names(&tool),
            ["ParsableCommand"]
        );
        assert!(ctx
            .get_unresolved_supertype_names(&id_of(&ctx, "f"))
            .is_empty());
        assert!(out.stats.resolved > 0);
        assert_eq!(out.deleted, out.stats.resolved);
        assert_eq!(out.parked, out.stats.unresolved);
        assert!(pending(&t).is_empty());
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn rit_a_supertype_answer_remembered_before_the_batch_is_read_again_after_it() {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        let tool = id_of(&ctx, "MyTool");
        assert!(ctx.get_supertype_nodes(&tool).is_empty(), "no conformance edge yet");
        let resolver = ReferenceResolver::new(&ctx);
        let mut out = StoreResolution::default();
        persist_batch(&t.store, &ctx, &resolver, &pending(&t), &mut out, &mut |_| {}).expect("persist");
        let names: Vec<String> = ctx
            .get_supertype_nodes(&tool)
            .into_iter()
            .map(|n| n.name)
            .collect();
        assert_eq!(names, ["Runner"], "the written edge, not the remembered empty answer");
    }
}
