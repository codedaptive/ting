// codechi:test rit
//! Fork `rubyAncestry` (name-matcher.ts:8945-8975).

use super::ruby_ancestry::ruby_ancestry;
use super::ruby_fixture::{ruby_node, ruby_project};
use super::ruby_memo::RubyMemo;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

#[test]
fn ruby_ancestry_walks_in_method_lookup_order() {
    let ctx = ruby_project();
    let memo = RubyMemo::default();
    let widget = ["Shop::Tracked", "Shop::Widget", "Shop::Loud", "Kernelish", "Finder", "Shop::Base", "Shop::Helpers"];
    let widget_instance = ["Shop::Tracked", "Shop::Widget", "Shop::Loud", "Kernelish", "Shop::Base", "Shop::Helpers"];
    for (qn, instance, want) in [
        ("Shop::Widget", false, &widget[..]),
        ("Shop::Widget", true, &widget_instance[..]),
        ("Shop::Base", false, &["Shop::Base", "Shop::Loud", "Shop::Helpers"][..]),
        ("Unknown", false, &["Unknown"][..]),
    ] {
        assert_eq!(&*ruby_ancestry(qn, &ctx, &memo, instance), want, "{qn} {instance}");
    }
}

#[test]
fn ruby_ancestry_stops_at_250_names() {
    let mut ctx = MemoryContext::default();
    let source: String = (0..300).map(|i| format!("class C{i} < C{}\nend\n", i + 1)).collect();
    ctx.add_file("chain.rb", &source);
    for i in 0..300u32 {
        let lines = (2 * i + 1, 2 * i + 2);
        ctx.add_node(ruby_node(&format!("c{i}"), NodeKind::Class, &format!("C{i}"), "chain.rb", lines, false));
    }
    let ancestry = ruby_ancestry("C0", &ctx, &RubyMemo::default(), false);
    assert_eq!((ancestry.len(), ancestry.last().map(String::as_str)), (250, Some("C249")));
}
