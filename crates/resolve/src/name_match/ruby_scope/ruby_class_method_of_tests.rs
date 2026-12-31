// codechi:test rit
//! Fork `rubyClassMethodOf` (name-matcher.ts:9050-9078).

use super::ruby_class_method_of::ruby_class_method_of;
use super::ruby_fixture::ruby_project;
use super::ruby_memo::RubyMemo;

#[test]
fn ruby_class_method_of_walks_superclasses_and_mixins() {
    let ctx = ruby_project();
    let memo = RubyMemo::default();
    for (qn, name, want) in [
        ("Shop::Widget", "build", Some("base-build")),
        ("Shop::Widget", "find", Some("finder-find")),
        ("Shop::Widget", "make", Some("loud-make")),
        ("Shop::Base", "make", Some("loud-make")),
        ("Shop::Widget", "shout", None),
        ("Shop::Widget", "go", None),
        ("Shop::Widget", "track", None),
    ] {
        let got = ruby_class_method_of(qn, name, &ctx, &memo).map(|n| n.id);
        assert_eq!(got.as_deref(), want, "{qn}.{name}");
    }
}
