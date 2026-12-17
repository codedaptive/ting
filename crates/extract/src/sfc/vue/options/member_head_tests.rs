// codechi:test rit
use super::{member_head, MemberKey};
use ::source_files::js::js_view;

fn head(text: &str) -> Option<(usize, MemberKey)> {
    let units: Vec<u16> = text.encode_utf16().collect();
    member_head(&units, &js_view(&units), 0, units.len())
}

fn named(len: usize, name: &str) -> Option<(usize, MemberKey)> {
    Some((len, MemberKey::Named(name.into())))
}

#[test]
fn names_plain_prefixed_and_generator_keys() {
    assert_eq!(head("handleLogin() {}"), named(11, "handleLogin"));
    assert_eq!(head("async handleLogin() {}"), named(17, "handleLogin"));
    assert_eq!(head("get  full() {}"), named(9, "full"));
    assert_eq!(head("*gen() {}"), named(4, "gen"));
}

#[test]
fn a_prefix_word_alone_is_the_key() {
    // The lookahead after the prefix's spaces does not admit `*`, so `async *gen` is a member named `async`.
    assert_eq!(head("async *gen() {}"), named(5, "async"));
    assert_eq!(head("async() {}"), named(5, "async"));
    assert_eq!(head("get: 1"), named(3, "get"));
    assert_eq!(head("set (v) {}"), named(3, "set"), "a `(` after the spaces is no key");
    assert_eq!(head("getter() {}"), named(6, "getter"));
    assert_eq!(head("get 'x\nq'"), named(3, "get"), "an unclosed quoted key falls back to the bare word");
}

#[test]
fn quoted_computed_and_spread_heads() {
    assert_eq!(head("'form.email'(v) {}"), named(12, "form.email"));
    assert_eq!(head("\"é\": 1"), named(3, "é"));
    assert_eq!(head("[KEY]() {}"), Some((1, MemberKey::Computed)));
    assert_eq!(head("...mapGetters(['user'])"), Some((3, MemberKey::Spread)));
    assert_eq!(head("'a\nb': 1"), None);
    assert_eq!(head("1: 2"), None);
}
