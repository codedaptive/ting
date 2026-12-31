// codechi:test zit
use super::pair_brackets::pair_brackets;
use super::read_impls::read_impls;

#[test]
fn impl_and_trait_items_are_read_with_their_generics() {
    let code = "impl<T: A> S<T> where T: B { }\npub trait Tr<U>: Sup { }\nunsafe impl Send for S {}";
    let blocks = read_impls(code, &pair_brackets(code));
    let kinds: Vec<(bool, &str)> = blocks.iter().map(|b| (b.is_trait, b.generics.as_str())).collect();
    assert_eq!(kinds, [(false, "T: A"), (true, "U"), (false, "")]);
    assert_eq!(blocks[0].where_clause.trim(), "T: B");
    assert_eq!(&code[blocks[0].from..=blocks[0].to], "{ }");
}

#[test]
fn an_impl_trait_type_is_no_block() {
    let code = "fn f(x: impl Fn()) -> impl Iterator<Item = u8> { x }";
    assert!(read_impls(code, &pair_brackets(code)).is_empty());
}
