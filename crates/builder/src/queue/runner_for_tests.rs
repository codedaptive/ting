// codechi:test zit
use super::Lane;
use super::lane_of::lane_of;

#[test]
fn layer_record_selects_the_lane() {
    for (layered, expected) in [(false, Lane::Base), (true, Lane::Overlay)] {
        assert_eq!(lane_of(layered), expected, "layered={layered}");
    }
}
