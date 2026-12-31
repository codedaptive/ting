// codechi:test zut
use super::*;
#[test]
fn line_numbers_never_get_grouping_separators() {
    assert_eq!(
        diagnostic_range_label(&serde_json::json!([1000, 1500])),
        "1000-1500"
    );
    assert_eq!(
        diagnostic_range_label(&serde_json::json!([2000, 2000])),
        "2000"
    );
}
