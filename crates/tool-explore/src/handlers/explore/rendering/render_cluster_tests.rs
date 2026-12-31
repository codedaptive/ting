// codechi:test zit
use super::explore_render_fixture_tests::{plan, range};
use super::*;
#[test]
fn a_served_cluster_is_a_pointer_without_new_source() {
    let text = (1..=10)
        .map(|i| format!("line{i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut p = plan(&text, vec![range(1, 10, 10.0)]);
    p.served
        .push(crate::explore::session::ExploreLineRange { start: 1, end: 10 });
    let rendered = render_cluster(&p, &p.clusters[0], 1000, 1000, None);
    assert!(rendered.parts.is_empty());
    assert_eq!(rendered.covered, p.served);
}
#[test]
fn a_served_span_under_the_eight_line_floor_is_reserved_and_rendered_again() {
    let mut p = plan("a\nb\nc\nd", vec![range(1, 4, 10.0)]);
    p.served
        .push(crate::explore::session::ExploreLineRange { start: 1, end: 4 });
    let rendered = render_cluster(&p, &p.clusters[0], 1000, 1000, None);
    assert!(!rendered.parts.is_empty());
    assert!(rendered.covered.is_empty());
}
