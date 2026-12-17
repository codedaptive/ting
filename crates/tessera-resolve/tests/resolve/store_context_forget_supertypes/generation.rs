//! StoreContext generation and name-memo invalidation outcomes across resolve and the real store.
//! Shared fixtures and selective-invalidation coverage stay in the parent.

use super::{class, extends, ids, supertype_reference};
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_store::StoreContext;
use ::graph_data::StoreBatch;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_store_context_generation_is_stable_across_reads", || {
        let t = crate::support::temp_store("supertype-generation-reads");
        let nodes = [class("A"), class("B")];
        let edges = [extends("A", "B")];
        let refs = [supertype_reference("A", "Missing")];
        t.store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                edges: &edges,
                references: &refs,
                ..StoreBatch::default()
            })
            .expect("write the hierarchy");
        let ctx = StoreContext::new(&t.store, t.root());
        let generation = ctx.supertype_generation();
        for _ in 0..3 {
            assert_eq!(ctx.supertype_generation(), generation);
            assert_eq!(ids(ctx.get_supertype_nodes("A")), ["B"]);
            assert_eq!(ctx.get_unresolved_supertype_names("A"), ["Missing"]);
            assert_eq!(ctx.get_node_by_id("A").expect("stored A").id, "A");
            assert_eq!(ctx.supertype_generation(), generation);
        }
    }),
    ("rit_store_context_each_forget_changes_generation", || {
        let t = crate::support::temp_store("supertype-generation-forget");
        let ctx = StoreContext::new(&t.store, t.root());
        for node_ids in [&["A"][..], &[][..], &["A"][..]] {
            let before = ctx.supertype_generation();
            ctx.forget_supertypes(node_ids.iter().copied());
            let after = ctx.supertype_generation();
            assert_ne!(after, before, "every forget call advances the generation");
            assert!(ctx.get_supertype_nodes("A").is_empty());
            assert_eq!(ctx.supertype_generation(), after, "reads do not advance it");
        }
    }),
    ("rit_store_context_forget_exposes_new_supertype_edge", || {
        let t = crate::support::temp_store("supertype-generation-new-edge");
        let nodes = [class("A"), class("B"), class("C")];
        let edges = [extends("A", "B")];
        t.store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                edges: &edges,
                ..StoreBatch::default()
            })
            .expect("write the initial hierarchy");
        let ctx = StoreContext::new(&t.store, t.root());
        let before = ctx.supertype_generation();
        assert_eq!(ids(ctx.get_supertype_nodes("A")), ["B"]);
        let new_edges = [extends("A", "C")];
        t.store
            .write_batch(&StoreBatch {
                edges: &new_edges,
                ..StoreBatch::default()
            })
            .expect("persist the next batch's supertype edge");
        assert_eq!(
            ids(ctx.get_supertype_nodes("A")),
            ["B"],
            "the warmed answer"
        );
        assert_eq!(
            ctx.supertype_generation(),
            before,
            "a store write alone is not invalidation"
        );
        ctx.forget_supertypes(["A"]);
        let after = ctx.supertype_generation();
        assert_ne!(after, before);
        for _ in 0..2 {
            let mut targets = ids(ctx.get_supertype_nodes("A"));
            targets.sort();
            assert_eq!(targets, ["B", "C"], "the new edge joins the existing edge");
            assert_eq!(ctx.supertype_generation(), after);
        }
    }),
    ("rit_store_context_forget_exposes_new_supertype_name", || {
        let t = crate::support::temp_store("supertype-generation-new-name");
        let nodes = [class("A")];
        let refs = [supertype_reference("A", "Missing")];
        t.store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                references: &refs,
                ..StoreBatch::default()
            })
            .expect("write the initial extends reference");
        let ctx = StoreContext::new(&t.store, t.root());
        let before = ctx.supertype_generation();
        assert_eq!(ctx.get_unresolved_supertype_names("A"), ["Missing"]);

        let mut next = supertype_reference("A", "Next");
        next.reference_kind = ::shared_model::EdgeKind::Implements.into();
        let new_refs = [next];
        t.store
            .write_batch(&StoreBatch {
                references: &new_refs,
                ..StoreBatch::default()
            })
            .expect("persist the next batch's implements reference");
        assert_eq!(
            ctx.get_unresolved_supertype_names("A"),
            ["Missing"],
            "a store write alone leaves the warmed names memo unchanged"
        );
        assert_eq!(ctx.supertype_generation(), before);

        ctx.forget_supertypes(["A"]);
        let after = ctx.supertype_generation();
        assert_ne!(after, before);
        for _ in 0..2 {
            assert_eq!(ctx.get_unresolved_supertype_names("A"), ["Missing", "Next"]);
            assert_eq!(ctx.supertype_generation(), after);
        }
    }),
];
