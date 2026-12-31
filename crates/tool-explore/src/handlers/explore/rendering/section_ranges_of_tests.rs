// codechi:test zit
use super::explore_render_fixture_tests::{plan, range};
use super::*;
#[test]
fn oversize_spines_never_pad_into_the_elided_middle() {
    let text = "line\n".repeat(500);
    let mut r = range(10, 450, 10.0);
    r.spine = true;
    r.spine_call_line = Some(300);
    let mut p = plan(&text, vec![r.clone()]);
    p.oversize.push(r);
    let spans = section_ranges_of(&p, 10, 450);
    assert_eq!(spans.len(), 2);
    assert_eq!((spans[0].start, spans[0].end), (10, 14));
    assert_eq!((spans[1].start, spans[1].end), (272, 328));
}
