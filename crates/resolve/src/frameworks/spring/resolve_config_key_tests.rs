// codechi:test rit
use super::resolve_config_key::resolve_config_key;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

fn key_ref(name: &str, kind: EdgeKind, language: Language) -> UnresolvedRef {
    uref("binding", name, ReferenceKind::Edge(kind), "src/App.java", language, 3)
}

/// One `server.port` constant per file, its id the file path, every file indexed.
fn config(files: &[&str]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for file in files {
        ctx.add_file(file, "");
        ctx.add_node(node(file, NodeKind::Constant, "port", "server.port", file, Language::Yaml, 2));
    }
    ctx
}

fn pick(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<(String, f64)> {
    resolve_config_key(r, ctx).map(|a| (a.target_node_id, a.confidence))
}

// Fork java.ts:106-119: one relaxed-binding match at 0.9, from Java or Kotlin.
#[test]
fn zut_single_relaxed_match_at_point_nine() {
    let ctx = config(&["application.yml"]);
    assert_eq!(pick(&ctx, &key_ref("SERVER.PORT", EdgeKind::References, Language::Java)), Some(("application.yml".to_string(), 0.9)));
    assert_eq!(pick(&ctx, &key_ref("server.port", EdgeKind::References, Language::Kotlin)), Some(("application.yml".to_string(), 0.9)));
    assert_eq!(pick(&ctx, &key_ref("server.po-rt", EdgeKind::References, Language::Java)), Some(("application.yml".to_string(), 0.9)));
    assert_eq!(pick(&ctx, &key_ref("server.host", EdgeKind::References, Language::Java)), None);
}

// Fork java.ts:106-111: only a dotted `references` ref without `::`, from Java or Kotlin, is a key.
#[test]
fn zut_other_references_are_not_keys() {
    let mut ctx = config(&["application.yml"]);
    ctx.add_node(node("flat", NodeKind::Constant, "port", "port", "application.yml", Language::Yaml, 3));
    ctx.add_node(node("colons", NodeKind::Constant, "port", "app::server.port", "application.yml", Language::Yaml, 4));
    assert_eq!(pick(&ctx, &key_ref("server.port", EdgeKind::Calls, Language::Java)), None);
    assert_eq!(pick(&ctx, &key_ref("server.port", EdgeKind::References, Language::Scala)), None);
    assert_eq!(pick(&ctx, &key_ref("app::server.port", EdgeKind::References, Language::Java)), None);
    assert_eq!(pick(&ctx, &key_ref("port", EdgeKind::References, Language::Java)), None);
}

// Fork java.ts:121-133: of several, a base file beats a profile file, then the shorter basename, at 0.75.
#[test]
fn zut_several_matches_rank_base_file_then_shorter_basename() {
    let ctx = config(&["application-prod.yml", "bootstrap.properties", "application-dev.yml"]);
    assert_eq!(pick(&ctx, &key_ref("server.port", EdgeKind::References, Language::Java)), Some(("bootstrap.properties".to_string(), 0.75)));
    let ctx = config(&["application-prod.yml", "application-dev.yml"]);
    assert_eq!(pick(&ctx, &key_ref("server.port", EdgeKind::References, Language::Java)), Some(("application-dev.yml".to_string(), 0.75)));
    let ctx = config(&["app.yml", "APPLICATION.YML"]);
    assert_eq!(pick(&ctx, &key_ref("server.port", EdgeKind::References, Language::Java)), Some(("APPLICATION.YML".to_string(), 0.75)));
}

// Fork java.ts:132: `score(a) <= score(b) ? a : b` keeps the first of equal scores (files in sorted order).
#[test]
fn zut_equal_scores_keep_the_first() {
    let ctx = config(&["src/test/resources/application.yml", "src/main/resources/application.yml"]);
    assert_eq!(pick(&ctx, &key_ref("server.port", EdgeKind::References, Language::Java)), Some(("src/main/resources/application.yml".to_string(), 0.75)));
}
