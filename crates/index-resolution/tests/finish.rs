use graph_data::GraphError;
use graph_api::SyncReads;
use graph_memory::MemoryGraph;
use index_data::IndexPhase;
use index_resolution::link_and_prune;
use index_types::ResolutionOutcome;
use resolve_synthesis_graph::SYNTHESIS_PENDING_KEY;

#[test]
fn finish_order() {
    for (fresh, cancelled, enabled, fail) in [
        (true, false, true, false), (false, false, true, false), (false, true, true, false),
        (false, false, false, false), (false, false, true, true),
    ] {
        let graph = MemoryGraph::default();
        let mut result = index_data::IndexResult::new(0, 0.0);
        result.cancelled = cancelled;
        let mut reports = vec![];
        let mut pruned = false;
        let ran = enabled && !cancelled && !fail;
        link_and_prune(&graph, ".".as_ref(), fresh, 9, &mut result,
            &mut |p| reports.push((p.phase, p.current, p.total)), |result, _| {
                if fail { return Err(GraphError::ReadOnly); }
                if result.cancelled || !enabled {
                    return Ok(ResolutionOutcome::NotRun { reason: "skipped".into() });
                }
                Ok(ResolutionOutcome::Ran(Default::default()))
            }, || {
                assert_eq!(graph.metadata(SYNTHESIS_PENDING_KEY).unwrap().is_some(), ran);
                pruned = true;
            });
        assert_eq!(result.success, !cancelled && !fail);
        assert_eq!(pruned, !fresh && result.success);
        assert_eq!(graph.metadata(SYNTHESIS_PENDING_KEY).unwrap().as_deref(), ran.then_some("0"));
        if ran {
            assert_eq!(reports.len(), 2);
            assert_eq!(reports[0], (IndexPhase::Linking, 0, reports[1].2));
            assert_eq!(reports[1].1, reports[1].2);
            assert_eq!(result.edges_created, 0);
        } else {
            assert!(reports.is_empty());
        }
    }
}
