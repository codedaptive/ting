// codechi:test zut
use super::MemberKey;

#[test]
fn compares_by_variant_and_name() {
    assert_eq!(MemberKey::Named("a".into()), MemberKey::Named("a".into()));
    assert_ne!(MemberKey::Named("a".into()), MemberKey::Named("b".into()));
    assert_ne!(MemberKey::Computed, MemberKey::Spread);
}
