// codechi:test rit
use super::resolve_config_prefix::resolve_config_prefix;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

/// `application.yml` holding one constant per `(id, dotted key)`, in that order.
fn config(keys: &[(&str, &str)]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("application.yml", "");
    for (line, (id, key)) in (1u32..).zip(keys) {
        ctx.add_node(node(id, NodeKind::Constant, key.rsplit('.').next().unwrap_or(key), key, "application.yml", Language::Yaml, line));
    }
    ctx
}

fn prefix_ref(name: &str, language: Language) -> UnresolvedRef {
    uref("cp", name, ReferenceKind::Edge(EdgeKind::References), "src/Props.java", language, 2)
}

fn pick(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<(String, f64)> {
    resolve_config_prefix(r, ctx).map(|a| (a.target_node_id, a.confidence))
}

// Fork java.ts:73-88; frameworks-integration.test.ts:722-732: the shortest key under the prefix, at 0.85.
#[test]
fn zut_shortest_canonical_key_under_the_prefix() {
    let ctx = config(&[("token", "app.cache.name.user-token"), ("enabled", "app.cache.enabled"), ("other", "db.url")]);
    assert_eq!(pick(&ctx, &prefix_ref("app.cache:prefix", Language::Java)), Some(("enabled".to_string(), 0.85)));
    assert_eq!(pick(&ctx, &prefix_ref("App.Cache:prefix", Language::Java)), Some(("enabled".to_string(), 0.85)));
}

// Fork java.ts:85-87: `<=` keeps the first of equal lengths.
#[test]
fn zut_equal_lengths_keep_the_first() {
    let ctx = config(&[("b", "app.cache.b"), ("a", "app.cache.a")]);
    assert_eq!(pick(&ctx, &prefix_ref("app.cache:prefix", Language::Java)), Some(("b".to_string(), 0.85)));
}

// Fork java.ts:73-82: no language gate on prefixes; no key under the prefix, or no sentinel, is no answer.
#[test]
fn zut_any_language_and_misses() {
    let ctx = config(&[("enabled", "app.cache.enabled")]);
    assert_eq!(pick(&ctx, &prefix_ref("app.cache:prefix", Language::Scala)), Some(("enabled".to_string(), 0.85)));
    assert_eq!(pick(&ctx, &prefix_ref("db:prefix", Language::Java)), None);
    assert_eq!(pick(&ctx, &prefix_ref("app.cache", Language::Java)), None);
}
