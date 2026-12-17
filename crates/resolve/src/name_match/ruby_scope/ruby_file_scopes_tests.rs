// codechi:test rit
//! Fork `RUBY_FILE_SCOPES` (name-matcher.ts:9033-9036).

use super::ruby_file_scopes::ruby_file_scopes;
use super::ruby_fixture::ruby_project;
use super::ruby_memo::RubyMemo;

#[test]
fn ruby_file_scopes_orders_by_span_then_index_order() {
    let ctx = ruby_project();
    let memo = RubyMemo::default();
    for (file, want) in [
        ("lib/base.rb", &["Shop::Helpers", "Shop::Loud", "Shop::Tracked", "Shop::Base", "Shop::Widget", "Shop"][..]),
        ("lib/finder.rb", &["Finder"][..]),
        ("lib/none.rb", &[][..]),
    ] {
        let qns: Vec<String> = ruby_file_scopes(file, &ctx, &memo).iter().map(|n| n.qualified_name.clone()).collect();
        assert_eq!(qns, want, "{file}");
    }
}
