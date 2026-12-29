// codechi:test zut
use super::graph_problem;
use crate::builder::graph_need::GraphNeed;
use crate::GraphTarget;

fn prepare() -> GraphNeed {
    let target = GraphTarget {
        repository: "/repo/.git".into(),
        dir: "/repo".into(),
        branch: "main".into(),
        commit: "c1".into(),
        parent: None,
        scope_digest: "s1".into(),
    };
    GraphNeed::Prepare(target, true)
}

#[test]
fn only_a_graph_that_cannot_arrive_releases_the_waiting_build() {
    let unread = || GraphNeed::Unread("could not read the graph registry".into());
    for (name, need, failed, active, problem) in [
        ("unread", Some(unread()), false, false, Some("could not read the graph registry")),
        ("failed", Some(prepare()), true, false, Some("failed")),
        ("failed, cached", None, true, false, Some("failed")),
        ("missing, so queued", Some(prepare()), false, false, None),
        ("being prepared", Some(prepare()), false, true, None),
        ("being prepared, cached", None, false, true, None),
        ("failed, retry queued", None, true, true, None),
        ("published", Some(GraphNeed::Ready(Vec::new())), false, false, None),
    ] {
        let got = graph_problem(need.as_ref(), failed, active);
        assert_eq!(got.is_some(), problem.is_some(), "{name}: {got:?}");
        assert!(got.unwrap_or_default().contains(problem.unwrap_or_default()), "{name}");
    }
}
