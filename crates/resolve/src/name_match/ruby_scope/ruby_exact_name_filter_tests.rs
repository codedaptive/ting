// codechi:test rit
//! The Ruby branch of the exact-name filter (fork name-matcher.ts:14557, 14589).

use super::ruby_exact_name_filter::ruby_exact_name_filter;
use super::ruby_fixture::{ruby_node, ruby_project};
use super::ruby_memo::RubyMemo;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn ruby_exact_name_filter_keeps_a_bare_call_in_its_class_ancestry() {
    let ctx = ruby_project();
    let memo = RubyMemo::default();
    let other = ruby_node("other", NodeKind::Method, "Other::helper", "o.rb", (1, 1), false);
    let own = ruby_node("own", NodeKind::Method, "Shop::Helpers::helper", "o.rb", (1, 1), false);
    let class = ruby_node("class", NodeKind::Class, "Other::helper", "o.rb", (1, 1), false);
    for (name, kind, want) in [
        ("helper", EdgeKind::Calls, Some((false, true, true))),
        ("helper?", EdgeKind::Calls, Some((false, true, true))),
        ("a.helper", EdgeKind::Calls, None),
        ("helper", EdgeKind::References, None),
    ] {
        let r = uref("widget-run", name, kind.into(), "lib/base.rb", Language::Ruby, 21);
        let got = ruby_exact_name_filter(&r, &ctx, &memo).map(|admits| (admits(&other), admits(&own), admits(&class)));
        assert_eq!(got, want, "{name} {kind:?}");
    }
}
