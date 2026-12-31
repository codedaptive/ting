// codechi:test zit
use super::*;
use crate::explore::session::ExploreLineRange;
#[test]
fn clipping_never_claims_lines_past_eof() {
    let p = render_source_range("a\nb", ExploreLineRange { start: 1, end: 50 }, true).unwrap();
    assert_eq!(p.range.end, 2);
    assert_eq!(p.text, "1\ta\n2\tb");
}
