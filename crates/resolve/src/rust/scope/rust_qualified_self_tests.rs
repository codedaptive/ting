// codechi:test zut
use super::rust_qualified_self::rust_qualified_self;

fn qself(before: &str) -> Option<(String, Option<String>)> {
    rust_qualified_self(before)
}

#[test]
fn a_qualified_self_with_and_without_its_trait() {
    assert_eq!(qself("fn f() -> <T as Trait<A>>::"), Some(("T".into(), Some("Trait".into()))));
    assert_eq!(qself("x: <Self as crate::Handler>::"), Some(("Self".into(), Some("Handler".into()))));
    assert_eq!(qself("<&'a mut Ready>::"), Some(("Ready".into(), None)));
}

#[test]
fn a_turbofish_or_plain_path_is_none() {
    assert_eq!(qself("Vec::<T>::"), None);
    assert_eq!(qself("io::"), None);
}
