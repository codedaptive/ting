//! `clear_caches` drops what the resolver read from the graph.

use resolve_driver::ReferenceResolver;
use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::node;
use ::resolve_base_model::test_support::uref;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

/// The resolver's answer to a bare PHP call to `name` written on `line` of `main.php`.
fn php_call(resolver: &ReferenceResolver<'_>, name: &str, line: u32) -> Option<String> {
    let kind = ReferenceKind::Edge(EdgeKind::Calls);
    let call = uref("caller", name, kind, "main.php", Language::Php, line);
    resolver.resolve_one(&call).map(|m| m.target_node_id)
}

// Fork 4fdda779 name-matcher.ts:4522-4537, 14626-14627: a bare PHP call reads its line
// (`ref_line`). The resolver's `exact` memo keeps that read for its life, so two calls in one file
// read it once; `clear_caches` forgets it.
#[test]
fn the_resolvers_file_reads_are_shared_until_its_caches_clear() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.php", "<?php\nredirect($url);\nview('x');\n");
    for name in ["redirect", "view"] {
        let qualified = format!("helpers.php::{name}");
        let (file, language) = ("helpers.php", Language::Php);
        let helper = node(name, NodeKind::Function, name, &qualified, file, language, 1);
        ctx.add_node(helper);
    }
    let mut resolver = ReferenceResolver::new(&ctx);
    assert_eq!(php_call(&resolver, "redirect", 2).as_deref(), Some("redirect"));
    assert_eq!(php_call(&resolver, "view", 3).as_deref(), Some("view"));
    assert_eq!(ctx.reads("main.php"), 1);
    resolver.clear_caches();
    assert_eq!(php_call(&resolver, "view", 3).as_deref(), Some("view"));
    assert_eq!(ctx.reads("main.php"), 2);
}
