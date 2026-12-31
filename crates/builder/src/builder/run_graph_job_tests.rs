// codechi:test zit
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use super::builder_test_support::idle_shared;
use super::run_graph_job::run_graph_job;
use crate::GraphTarget;

mod integration {
    use super::*;

    macro_rules! rows {
        ($($name:ident: $from_nothing:expr),* $(,)?) => {$ (
            mod $name {
                use super::*;

                #[test]
                fn run_graph_job_drops_work_that_passed_the_ceiling() {
                    let (shared, _) = idle_shared(stringify!($name));
                    let over = Arc::new(AtomicBool::new(false));
                    let depth = over.clone();
                    shared.lock().queue.depth = Arc::new(move |path| {
                        (path == Path::new("/folder") && depth.load(Ordering::SeqCst)).then_some(9)
                    });
                    let target = GraphTarget {
                        repository: "/common".into(), dir: "/common".into(), branch: "main".into(),
                        commit: "one".into(), parent: None, scope_digest: "scope".into(),
                    };
                    let job = {
                        let mut state = shared.lock();
                        let id = state.queue.enqueue_graph(&target, $from_nothing, "/folder").unwrap();
                        let job = state.queue.lease_next().unwrap();
                        assert_eq!(job.id, id);
                        job
                    };
                    over.store(true, Ordering::SeqCst);
                    assert!(matches!(run_graph_job(&shared, &job), Ok(None)));
                    let registry = ::store::registry::Registry::open(&shared.options.state_dir).unwrap().read().unwrap();
                    assert!(registry.graphs.is_empty(), "an over-ceiling graph was published");
                    assert!(registry.branches.is_empty(), "an over-ceiling graph acquired a branch pointer");
                }
            }
        )*};
    }

    rows!(prepare_graph: false, build_root_graph: true);
}
