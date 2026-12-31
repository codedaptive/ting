// codechi:test rit
//! Fork `rubyMethodsOf` (name-matcher.ts:8998-9020).

use super::ruby_fixture::ruby_project;
use super::ruby_memo::RubyMemo;
use super::ruby_methods_of::ruby_methods_of;

#[test]
fn ruby_methods_of_keeps_the_owners_methods() {
    let ctx = ruby_project();
    let memo = RubyMemo::default();
    for (owner, name, want) in [
        ("Shop::Widget", "build", &["widget-build"][..]),
        ("Shop::Base", "build", &["base-build"][..]),
        ("Shop", "build", &[][..]),
        ("Shop::Loud::ClassMethods", "make", &["loud-make"][..]),
        ("Shop::Widget", "Widget", &[][..]),
    ] {
        let ids: Vec<String> = ruby_methods_of(owner, name, &ctx, &memo).into_iter().map(|n| n.id).collect();
        assert_eq!(ids, want, "{owner}::{name}");
    }
}
