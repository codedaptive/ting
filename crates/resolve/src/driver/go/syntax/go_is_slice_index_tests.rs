// codechi:test zut
use super::go_is_slice_index;

#[test]
fn a_top_level_colon_makes_slice_bounds() {
    // Fork name-matcher.ts:27623-27626.
    let rows = [("1:2", true), (":", true), ("i", false), ("m[a:b]", false)];
    for (inner, want) in rows {
        assert_eq!(go_is_slice_index(inner), want, "{inner:?}");
    }
}
