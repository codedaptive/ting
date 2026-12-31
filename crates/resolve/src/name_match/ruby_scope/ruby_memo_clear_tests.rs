// codechi:test rit
//! `RubyMemo::clear` forgets what the scope reading worked out.

use super::ruby_ancestry::ruby_ancestry;
use super::ruby_fixture::ruby_project;
use super::ruby_memo::RubyMemo;
use super::ruby_methods_of::ruby_methods_of;
use super::ruby_scope_at::ruby_scope_at;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn zut_a_cleared_ruby_memo_holds_nothing() {
    let ctx = ruby_project();
    let memo = RubyMemo::default();
    ruby_ancestry("Shop::Widget", &ctx, &memo, true);
    ruby_methods_of("Shop::Widget", "run", &ctx, &memo);
    ruby_scope_at(&uref("c", "run", EdgeKind::Calls.into(), "lib/base.rb", Language::Ruby, 21), &ctx, &memo);
    assert!(!memo.mixins.lock().unwrap().is_empty());
    assert!(!memo.ancestry.lock().unwrap().is_empty());
    assert!(!memo.method_owners.lock().unwrap().is_empty());
    assert!(!memo.file_scopes.lock().unwrap().is_empty());
    memo.clear();
    assert!(memo.mixins.lock().unwrap().is_empty());
    assert!(memo.ancestry.lock().unwrap().is_empty());
    assert!(memo.method_owners.lock().unwrap().is_empty());
    assert!(memo.file_scopes.lock().unwrap().is_empty());
}
