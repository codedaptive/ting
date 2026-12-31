use super::{
    absorb_batch::absorb_batch,
    cold_run_tests::{context, reference, run},
    ColdTally,
};
use crate::store_driver::parallel_chunks::resolve_chunk;
use ::resolve_base::{context::ResolutionContext, import_resolver::JsImportResolver};
use ::shared::EdgeKind;
#[test]
fn keeps_valid_edges_and_tracks_original_rows() {
    let refs = [
        reference(7, "Base", EdgeKind::Extends),
        reference(8, "ghost", EdgeKind::Calls),
    ];
    for (update, generation, names, count) in [(false, 0, vec!["Base"], 0), (true, 1, vec![], 1)] {
        let ctx = context(&refs);
        let run = run(&ctx);
        let imports = JsImportResolver::new();
        let mut chunk = resolve_chunk(&run.resolver(&imports), &refs, &mut |_| {});
        chunk.unresolved[0].reference_name = "normalized".into();
        let mut bad = chunk.edges[0].clone();
        bad.source = "missing".into();
        chunk.edges.push(bad);
        let mut bad = chunk.edges[0].clone();
        bad.target = "missing".into();
        chunk.type_member_edges.push(bad);
        let mut tally = ColdTally::default();
        absorb_batch(&ctx, &refs, chunk, update, &mut tally);
        assert_eq!(tally.resolution.dropped_edges, 2);
        assert_eq!(tally.resolution.deleted, 1);
        assert_eq!(tally.resolution.parked, 1);
        assert_eq!(tally.resolved_edges.len(), 1);
        assert_eq!(tally.failed_refs.len(), 1);
        assert_eq!(tally.failed_refs[0].reference_name, "ghost");
        assert_eq!(tally.failed_refs[0].row_id, Some(8));
        assert_eq!(ctx.supertype_generation(), generation);
        assert_eq!(ctx.get_unresolved_supertype_names("child"), names);
        assert_eq!(ctx.get_supertype_nodes("child").len(), count);
    }
}
