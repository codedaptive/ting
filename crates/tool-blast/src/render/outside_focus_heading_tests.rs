// codechi:test zut
use super::outside_focus_heading::outside_focus_heading;

#[test]
fn heading_carries_the_count() {
    assert_eq!(outside_focus_heading(7), "## Outside focus (7)");
}
