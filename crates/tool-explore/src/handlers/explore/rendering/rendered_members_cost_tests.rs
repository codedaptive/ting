// codechi:test zit
use super::explore_render_fixture_tests::{plan, range};
use super::*;
#[test]
fn prefix_pricing_matches_the_numbered_source_assembly() {
    let text = "  😀\r\n".repeat(50);
    let p = plan(&text, vec![]);
    let members = [range(2, 4, 1.0), range(30, 32, 1.0)];
    assert_eq!(
        rendered_members_cost(&p, &members),
        ::search::search::js_length(&bare_section_text(&parts_of_members(&p, &members)))
    );
}
