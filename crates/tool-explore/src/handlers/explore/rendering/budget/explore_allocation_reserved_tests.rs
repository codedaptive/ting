// codechi:test zit
use super::*;
#[test]
fn only_an_explicit_file_reservation_can_be_spent() {
    let a = ExploreAllocation {
        allowances: vec![("a.ts".into(), 10)],
        ..Default::default()
    };
    assert_eq!(a.reserved("a.ts"), Some(10));
    assert_eq!(a.reserved("b.ts"), None);
}
