// codechi:test zit
use super::explore_render_fixture_tests::{plan, range};
use super::*;
#[test]
fn members_are_sorted_merged_then_padded_once() {
    let p = plan("a\nb\nc\nd\ne\nf\ng\nh\ni\nj", vec![]);
    let parts = parts_of_members(&p, &[range(4, 6, 1.0), range(2, 4, 1.0)]);
    assert_eq!(parts.len(), 1);
    assert_eq!((parts[0].range.start, parts[0].range.end), (1, 9));
    assert!(parts[0].text.starts_with("1\ta\n"));
}
