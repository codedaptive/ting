// codechi:test zit
use super::first_apply_argument;
use super::test_support::with_first;

fn first_argument(source: &str) -> Option<String> {
    with_first(source, "apply_expression", |node| {
        first_apply_argument(node).map(|a| source[a.byte_range()].to_string())
    })
}

#[test]
fn a_curried_chain_gives_its_first_argument() {
    assert_eq!(first_argument("pkgs.callPackage ./pkgs/hello { }").as_deref(), Some("./pkgs/hello"));
    assert_eq!(first_argument("f a b c").as_deref(), Some("a"));
}

#[test]
fn a_single_apply_gives_its_argument() {
    assert_eq!(first_argument("f a").as_deref(), Some("a"));
}
