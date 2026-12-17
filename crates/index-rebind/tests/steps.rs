use graph_api::FileWrites;
use graph_data::{GraphError, StoreBatch};
use graph_memory::MemoryGraph;
use index_rebind::*;
use index_sync::SyncRun;
use index_types::{IndexOptions, ResolutionOutcome};
use shared_model::UnresolvedReference;

#[test]
fn empty_and_changed() {
    let graph = MemoryGraph::default();
    let options = IndexOptions { resolve: false, ..Default::default() };
    let run = SyncRun {
        root: ".".as_ref(), store: &graph, options: &options, indexed_at: 2,
        cancel: None, started: std::time::Instant::now(),
    };
    let paths = ["a.rs".to_string()];
    let names = ["name".to_string()];
    assert!(definition_pairs(&graph, &paths).unwrap().is_empty());
    assert!(!delta_opens_synthesis(&graph, &paths, &[]).unwrap());
    assert!(!delta_opens_synthesis(&graph, &paths, &names).unwrap());
    let edges = RebindEdges {
        by_name: &|names, ceiling, watermark| {
            assert_eq!(names, ["name"]);
            assert_eq!((ceiling, watermark), (500, Some(0)));
            Err(GraphError::ReadOnly)
        },
        by_language: &|_| panic!(), replace: &|_, _| panic!(),
    };
    assert!(!module_config_step(|| -> resolve_context_memory::MemoryContext { panic!() }, &run, &edges, &mut false, &mut || panic!()).unwrap());
    let mut result = index_data::IndexResult::new(0, 0.0);
    let changed = paths.into_iter().collect();
    rebind_step(&run, &edges, &names, &changed, &result, &mut false).unwrap();
    result.resolution = ResolutionOutcome::Ran(Default::default());
    rebind_step(&run, &edges, &[], &changed, &result, &mut false).unwrap();
    result.cancelled = true;
    rebind_step(&run, &edges, &names, &changed, &result, &mut false).unwrap();
    result.cancelled = false;
    assert_eq!(rebind_step(&run, &edges, &names, &changed, &result, &mut false), Err(GraphError::ReadOnly));
}

#[test]
fn sweep_and_refresh() {
    let graph = MemoryGraph::default();
    let mut result = index_data::IndexResult::new(0, 0.0);
    refresh_step(false, &result.resolution, || panic!()).unwrap();
    result.resolution = ResolutionOutcome::Ran(resolve_store_results::StoreResolution { edges: 2, ..Default::default() });
    refresh_step(true, &result.resolution, || panic!()).unwrap();
    assert_eq!(refresh_step(false, &result.resolution, || Err(GraphError::ReadOnly)), Err(GraphError::ReadOnly));
    sweep_step(&graph, &mut result, &mut |_| {}, |_, _| panic!());
    graph.write_batch(&StoreBatch { references: &[UnresolvedReference::default()], ..Default::default() }).unwrap();
    result.timings.resolve_ms = 5.0;
    sweep_step(&graph, &mut result, &mut |_| {}, |result, _| {
        result.timings.resolve_ms = 3.0;
        ResolutionOutcome::Ran(resolve_store_results::StoreResolution { edges: 4, ..Default::default() })
    });
    assert_eq!(result.timings.resolve_ms, 8.0);
    assert!(matches!(result.resolution, ResolutionOutcome::Ran(run) if run.edges == 6));
}

#[test]
fn sweep_failure() {
    let graph = MemoryGraph::default();
    graph.write_batch(&StoreBatch { references: &[UnresolvedReference::default()], ..Default::default() }).unwrap();
    let mut result = index_types::IndexResult::new(0, 0.0);
    sweep_step(&graph, &mut result, &mut |_| {}, |_, _| panic!());
    result.resolution = ResolutionOutcome::Ran(Default::default());
    result.cancelled = true;
    sweep_step(&graph, &mut result, &mut |_| {}, |_, _| panic!());
    result.cancelled = false;
    sweep_step(&graph, &mut result, &mut |_| {}, |_, _| ResolutionOutcome::Failed { error: "sweep".into() });
    assert!(matches!(result.resolution, ResolutionOutcome::Failed { error } if error == "sweep"));
}
