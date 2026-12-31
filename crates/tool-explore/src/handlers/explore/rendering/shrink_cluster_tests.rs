// codechi:test zit
use super::explore_render_fixture_tests::{plan, range};
use super::*;
#[test]
fn an_exact_member_outlives_a_larger_incidental_sibling() {
    let text = "  statement();\n".repeat(200);
    let p = plan(
        &text,
        vec![range(1, 10, EXACT_IMPORTANCE), range(10, 180, 1.0)],
    );
    let parts = shrink_cluster(&p, &p.clusters[0], 700, None).unwrap();
    assert!(parts
        .iter()
        .any(|p| p.range.start == 1 && p.range.end >= 10));
    assert!(parts.iter().all(|p| p.range.end < 180));
}
