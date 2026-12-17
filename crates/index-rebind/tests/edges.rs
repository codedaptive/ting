use graph_data::GraphError;
use graph_memory::MemoryGraph;
use index_rebind::{rebind_step, RebindEdges};
use index_sync::SyncRun;
use index_types::{IndexOptions, IndexResult, ResolutionOutcome};
use shared_model::{Edge, EdgeKind, Language};
use std::cell::Cell;
use std::time::Instant;
use store_types::ResolutionEdge;

fn row(id: i64, file: &str, name: Option<&str>) -> ResolutionEdge {
    let metadata = name.map(|s| [("refName".to_string(), s.into())].into_iter().collect());
    ResolutionEdge {
        edge_id: id,
        source_file_path: file.into(),
        source_language: Language::Rust,
        edge: Edge {
            source: file.into(), target: "method".into(), kind: EdgeKind::Calls,
            metadata, line: Some(id as u32), column: Some(2), provenance: None,
        },
    }
}

#[test]
fn reopen() {
    let graph = MemoryGraph::default();
    let options = IndexOptions::default();
    let run = SyncRun {
        root: ".".as_ref(), store: &graph, options: &options, indexed_at: 5,
        cancel: None, started: Instant::now(),
    };
    let mut result = IndexResult::new(1, 0.0);
    result.resolution = ResolutionOutcome::Ran(Default::default());
    for (changed, fail) in [(false, false), (true, false), (true, true)] {
        let calls = Cell::new(0);
        let edges = RebindEdges {
            by_language: &|_| panic!(),
            by_name: &|names, limit, watermark| {
                assert_eq!(names, ["method"]);
                assert_eq!((limit, watermark), (500, changed.then_some(0)));
                let mut rows = vec![row(1, "a.rs", Some("a.method")), row(2, "b.rs", None)];
                if changed { rows.push(row(3, "new.rs", Some("n.method"))); }
                rows.push(row(4, "a.rs", Some("b.method")));
                Ok(rows)
            },
            replace: &|ids, refs| {
                calls.set(calls.get() + 1);
                assert_eq!(ids, [1, 4]);
                let sites: Vec<_> = refs.iter().map(|r| (r.reference_name.as_str(), r.line, r.column)).collect();
                assert_eq!(sites, [("a.method", 1, 2), ("b.method", 4, 2)]);
                assert!(refs.iter().all(|r| r.file_path.as_deref() == Some("a.rs")));
                if fail { Err(GraphError::ReadOnly) } else { Ok(ids.len()) }
            },
        };
        let fresh = if changed { ["new.rs".into()].into() } else { Default::default() };
        let mut pending = false;
        let outcome = rebind_step(&run, &edges, &["method".into()], &fresh, &result, &mut pending);
        assert_eq!(outcome, if fail { Err(GraphError::ReadOnly) } else { Ok(()) });
        assert_eq!(calls.get(), 1);
        assert!(!pending);
    }
}
