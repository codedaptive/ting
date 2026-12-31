// codechi:test rit
//! Fork `rubyScopeAt` (name-matcher.ts:9029-9039).

use super::ruby_fixture::ruby_project;
use super::ruby_memo::RubyMemo;
use super::ruby_scope_at::ruby_scope_at;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn ruby_scope_at_is_the_innermost_namespace() {
    let ctx = ruby_project();
    let memo = RubyMemo::default();
    for (line, want) in [(21, "Shop::Widget"), (3, "Shop::Helpers"), (1, "Shop"), (40, "")] {
        let r = uref("caller", "helper", EdgeKind::Calls.into(), "lib/base.rb", Language::Ruby, line);
        assert_eq!(ruby_scope_at(&r, &ctx, &memo), want, "line {line}");
    }
}
