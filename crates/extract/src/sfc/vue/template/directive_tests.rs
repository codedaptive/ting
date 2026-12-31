// codechi:test zut
use super::Directive;

#[test]
fn variants_are_distinct() {
    assert_eq!(Directive::For, Directive::For);
    assert_ne!(Directive::Slot, Directive::On);
    assert_ne!(Directive::On, Directive::Expr);
}
