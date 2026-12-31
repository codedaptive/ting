// codechi:test rit
//! Fork `isRubyMethodInScope` (name-matcher.ts:8866-8876).

use super::is_ruby_method_in_scope::is_ruby_method_in_scope;
use super::ruby_fixture::{ruby_node, ruby_project};
use super::ruby_memo::RubyMemo;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn is_ruby_method_in_scope_keeps_a_class_body_call_to_its_ancestry() {
    let ctx = ruby_project();
    let memo = RubyMemo::default();
    for (line, qn, want) in [
        (21, "Shop::Helpers::helper", true),
        (21, "Finder::helper", true),
        (21, "Other::helper", false),
        (21, "helper", true),
        (3, "Other::helper", true),
        (40, "Other::helper", true),
    ] {
        let r = uref("widget-run", "helper", EdgeKind::Calls.into(), "lib/base.rb", Language::Ruby, line);
        let method = ruby_node("m", NodeKind::Method, qn, "other.rb", (1, 1), false);
        assert_eq!(is_ruby_method_in_scope(&method, &r, &ctx, &memo), want, "line {line}, {qn}");
    }
}
