// codechi:test rit
use super::explore_render_fixture_tests::{plan, range};
use super::*;
use crate::explore::session::ExploreLineRange;
#[test]
fn a_continuation_note_is_paid_by_the_part_and_does_not_move_its_focus() {
    let text = "  quite_a_long_statement_to_make_room_for_the_continuation_note();\n".repeat(100);
    let p = plan(&text, vec![range(1, 100, 10.0)]);
    let original = vec![p
        .view
        .render(ExploreLineRange { start: 1, end: 100 })
        .unwrap()];
    let short = vec![p
        .view
        .render(ExploreLineRange { start: 1, end: 30 })
        .unwrap()];
    let out = note_cut_bodies(&p, &short, &original, &p.clusters[0], &[20]);
    assert!(out[0].range.end >= 20);
    assert!(out[0].text.contains("elided"));
    assert!(::search::search::js_length(&out[0].text) <= ::search::search::js_length(&short[0].text));
}
