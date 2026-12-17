// codechi:test zit
use super::explore_render_fixture_tests::{budget, plan, range};
use super::*;
#[test]
fn selected_clusters_are_returned_in_source_order_even_when_protected_tail_ranks_first() {
    let text = "  statement();\n".repeat(100);
    let p = plan(
        &text,
        vec![range(1, 4, 1.0), range(70, 74, EXACT_IMPORTANCE)],
    );
    let selected = select_source_clusters(&p, &budget());
    assert_eq!(selected.iter().map(|(i, _)| *i).collect::<Vec<_>>(), [0, 1]);
}
