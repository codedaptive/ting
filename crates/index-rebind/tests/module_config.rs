use graph_api::MetadataWrites;
use graph_data::GraphError;
use graph_memory::MemoryGraph;
use index_rebind::{module_config_step, RebindEdges};
use index_sync::SyncRun;
use resolve_base_snapshot::MODULE_CONFIG_METADATA_KEY;
use resolve_context_memory::disk_context;
use shared_model::Language;
use std::cell::Cell;

#[test]
fn changed_go_module() {
    let graph = MemoryGraph::default();
    let run = SyncRun {
        root: ".".as_ref(), store: &graph, options: &Default::default(), indexed_at: 2,
        cancel: None, started: std::time::Instant::now(),
    };
    let writes = Cell::new(0);
    let edges = RebindEdges {
        by_name: &|_, _, _| panic!(),
        by_language: &|language| {
            assert_eq!(language, Language::Go);
            assert_eq!(writes.get(), 1);
            Err(GraphError::ReadOnly)
        },
        replace: &|_, _| panic!(),
    };
    let context = || disk_context(&[("go.mod", "module sample".into())]);
    let mut pending = false;
    assert!(!module_config_step(context, &run, &edges, &mut pending, &mut || panic!()).unwrap());
    assert!(!pending);
    graph.set_metadata(MODULE_CONFIG_METADATA_KEY, r#"{"go.mod":"absent"}"#, 1).unwrap();
    let outcome = module_config_step(context, &run, &edges, &mut pending, &mut || {
        writes.set(writes.get() + 1);
        Ok(())
    });
    assert_eq!(outcome, Err(GraphError::ReadOnly));
    assert!(pending);
    assert_eq!(writes.get(), 1);
}
