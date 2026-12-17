// codechi:test rit
//! Fork `rubyAncestorMethod` (name-matcher.ts:9086-9098).

use super::ruby_ancestor_method::ruby_ancestor_method;
use super::ruby_fixture::ruby_project;
use super::ruby_memo::RubyMemo;
use super::ruby_method_kind::RubyMethodKind;

#[test]
fn ruby_ancestor_method_finds_the_first_ancestor_past_the_class() {
    let ctx = ruby_project();
    let memo = RubyMemo::default();
    for (qn, name, kind, want) in [
        ("Shop::Widget", "helper", None, Some("helpers-helper")),
        ("Shop::Widget", "shout", Some(RubyMethodKind::Instance), Some("loud-shout")),
        ("Shop::Widget", "build", None, Some("base-build")),
        ("Shop::Widget", "track", None, None),
        ("Shop::Widget", "run", None, None),
        ("Shop::Widget", "find", None, Some("finder-find")),
        ("Shop::Widget", "make", Some(RubyMethodKind::Class), Some("loud-make")),
    ] {
        let got = ruby_ancestor_method(qn, name, &ctx, &memo, kind).map(|n| n.id);
        assert_eq!(got.as_deref(), want, "{qn} {name} {kind:?}");
    }
}
