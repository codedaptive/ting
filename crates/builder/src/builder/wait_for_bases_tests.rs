// codechi:test zit
use super::builder_test_support::{idle_shared, layered_repo, repo};
use super::wait_for_bases::wait_for_bases;
use crate::JobKind;

#[test]
fn a_layers_open_waits_on_one_graph_and_a_plain_open_waits_on_nothing() {
    for (name, layered) in [("graph-wait-layer", true), ("graph-wait-plain", false)] {
        let (shared, _recorded) = idle_shared(name);
        let root = if layered { layered_repo(name) } else { repo(name) };
        let mut state = shared.lock();
        state.queue.enqueue(JobKind::Open, root.to_str().unwrap(), None, &[]).unwrap();
        let pending = state.queue.unclassified();
        state.queue.record_runners(crate::queue::classify_jobs(&shared.options.state_dir, pending));
        let runner = state.queue.pending_runners(&Default::default()).remove(0);
        for _ in 0..2 {
            let (checked, ready) = wait_for_bases(&shared, state, &runner);
            state = checked;
            assert_eq!(ready, !layered, "{name}");
            let waiting = state.queue.state().waiting;
            let graphs = waiting.iter().filter(|job| job.kind == JobKind::BuildRootGraph).count();
            assert_eq!((waiting.len() - graphs, graphs), (1, usize::from(layered)), "{name}");
        }
    }
}
