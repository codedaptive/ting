// codechi:test zit
use super::explore_render_fixture_tests::{plan, range};
use super::*;
#[test]
fn exact_sites_precede_spine_and_named_starts() {
    let mut r = range(1, 30, EXACT_IMPORTANCE);
    r.spine_call_line = Some(20);
    let mut p = plan("line\n", vec![r]);
    p.exact_focus.push((
        crate::explore::session::ExploreLineRange { start: 1, end: 30 },
        vec![10],
    ));
    assert_eq!(cluster_focus_lines(&p, &p.clusters[0]), [10, 20, 1]);
}
