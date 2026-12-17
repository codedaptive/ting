// codechi:test zit
use super::*;
use crate::explore::session::*;
#[test]
fn subtracts_at_u32_boundary_without_overflow() {
    let r = ExploreLineRange {
        start: 1,
        end: u32::MAX,
    };
    assert!(subtract_range(r, &[r]).is_empty());
}
