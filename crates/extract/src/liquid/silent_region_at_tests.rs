// codechi:test zut
use super::silent_region_at;

#[test]
fn finds_the_region_holding_an_index_end_excluded() {
    let regions = [(2, 5), (8, 9)];
    assert_eq!(silent_region_at(&regions, 2), Some((2, 5)));
    assert_eq!(silent_region_at(&regions, 4), Some((2, 5)));
    assert_eq!(silent_region_at(&regions, 5), None);
    assert_eq!(silent_region_at(&regions, 8), Some((8, 9)));
    assert_eq!(silent_region_at(&[], 0), None);
}
