// codechi:test rit
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

use super::scope_binds::scope_binds;
use super::span_tags::SpanTags;

fn page(ctx: &mut MemoryContext, src: &str) -> (Node, SpanTags) {
    ctx.add_file("src/a.jsx", src);
    let mut func = node("page", NodeKind::Function, "Page", "Page", "src/a.jsx", Language::Jsx, 1);
    func.end_line = 3;
    (func, SpanTags::new(src.to_string(), 1))
}

#[test]
fn a_parameter_or_a_destructured_name_is_bound() {
    // 4fdda779 callback-synthesizer.ts:2325-2333.
    let mut ctx = MemoryContext::default();
    let (func, names) = page(&mut ctx, "function Page({ Card }) {\n  return <Card/>;\n}");
    assert!(scope_binds(&names, &func, "Card", 2, "src/a.jsx", &ctx));
    let mut ctx = MemoryContext::default();
    let (func, names) = page(&mut ctx, "function Page(Card) {\n  return <Card/>;\n}");
    assert!(scope_binds(&names, &func, "Card", 2, "src/a.jsx", &ctx));
}

#[test]
fn a_name_written_only_in_tags_is_not_bound() {
    // 4fdda779 callback-synthesizer.ts:2331: `names.bare.has(name)` first.
    let mut ctx = MemoryContext::default();
    let (func, names) = page(&mut ctx, "function Page() {\n  return <Card/>;\n}");
    assert!(!scope_binds(&names, &func, "Card", 2, "src/a.jsx", &ctx));
}
