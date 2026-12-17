use index_sync::open_synthesis;
use graph_api::{FileWrites, MetadataWrites, SyncReads, SynthesisWrites};
use graph_data::{GraphError, StoreBatch};
use graph_memory::MemoryGraph;
use index_sync::{check_synthesis, sync_synthesis_due, SyncRun};
use index_types::IndexOptions;
use resolve_synthesis_graph::SYNTHESIS_PENDING_KEY;
use std::sync::atomic::{AtomicBool, Ordering};

#[test]
fn synthesis_becomes_pending_only_after_a_successful_mark() {
    // Existing state, change needs synthesis, failed step, expected calls and final state.
    for (mut pending, needed, fail, calls, expected) in [
        (true, true, None, (0, 0), true),
        (false, false, None, (1, 0), false),
        (false, true, None, (1, 1), true),
        (false, true, Some("check"), (1, 0), false),
        (false, true, Some("mark"), (1, 1), false),
    ] {
        let (mut checks, mut marks) = (0, 0);
        let step = |name: &str| {
            if fail == Some(name) {
                Err(GraphError::Backend(name.into()))
            } else {
                Ok(())
            }
        };
        let result = open_synthesis(
            &mut pending,
            || {
                checks += 1;
                step("check")?;
                Ok(needed)
            },
            || {
                marks += 1;
                step("mark")
            },
        );
        assert_eq!((checks, marks), calls, "failed step {fail:?}");
        assert_eq!(pending, expected, "failed step {fail:?}");
        match fail {
            None => result.unwrap(),
            Some(name) => {
                assert!(matches!(result, Err(GraphError::Backend(step)) if step == name))
            }
        }
    }
}

fn run<'a>(store: &'a MemoryGraph, options: &'a IndexOptions, cancel: Option<&'a AtomicBool>) -> SyncRun<'a, MemoryGraph> {
    SyncRun { store, root: ".".as_ref(), options, cancel, started: std::time::Instant::now(), indexed_at: 12 }
}

#[test]
fn file_changes_reach_the_marker_once() {
    let graph = MemoryGraph::default();
    let options = IndexOptions::default();
    let run = run(&graph, &options, None);
    let file = shared_model::FileRecord {
        path: "a.rs".into(), content_hash: "h".into(), language: shared_model::Language::Rust,
        size: 1, modified_at: 1, indexed_at: 1, node_count: 1, errors: None, generated: None,
    };
    graph.write_batch(&StoreBatch { files: &[file], ..Default::default() }).unwrap();
    graph.replace_synthesized_edges(&[], &["a.rs"]).unwrap();
    let mut pending = false;
    check_synthesis(&run, &mut pending, "other.rs", None).unwrap();
    assert!(!pending);
    assert_eq!(graph.metadata(SYNTHESIS_PENDING_KEY).unwrap(), None);
    check_synthesis(&run, &mut pending, "a.rs", None).unwrap();
    assert!(pending);
    assert_eq!(graph.metadata(SYNTHESIS_PENDING_KEY).unwrap().as_deref(), Some("1"));
    graph.set_metadata(SYNTHESIS_PENDING_KEY, "0", 13).unwrap();
    check_synthesis(&run, &mut pending, "a.rs", None).unwrap();
    assert_eq!(graph.metadata(SYNTHESIS_PENDING_KEY).unwrap().as_deref(), Some("0"));
}

#[test]
fn initial_synthesis_and_cancellation() {
    let graph = MemoryGraph::default();
    assert!(!sync_synthesis_due(&graph, false).unwrap());
    assert!(sync_synthesis_due(&graph, true).unwrap());
    graph.set_metadata(SYNTHESIS_PENDING_KEY, "1", 1).unwrap();
    assert!(sync_synthesis_due(&graph, false).unwrap());
    let options = IndexOptions::default();
    assert!(!run(&graph, &options, None).cancelled());
    let flag = AtomicBool::new(false);
    let active = run(&graph, &options, Some(&flag));
    assert!(!active.cancelled());
    flag.store(true, Ordering::SeqCst);
    assert!(active.cancelled());
}
